//! Timer state machine (`docs/architecture.md` §Timer State Machine).
//!
//! Pure and deterministic: every operation takes the current monotonic
//! `Instant` from the caller instead of reading a clock. Time is measured from
//! interval deadlines rather than by decrementing per-tick counters.
//!
//! Commands act on the state as it currently is. Callers must call
//! [`Timer::advance`] with the same `now` before issuing a command, so that any
//! deadline that has already passed is applied first.

use std::fmt;
use std::time::{Duration, Instant};

use crate::modules::presets::domain::TimeBlockConfig;
use crate::shared::error::AppError;

/// Length of the automatic transition between focus and break.
pub const TRANSITION_COUNTDOWN: Duration = Duration::from_secs(10);

/// A timed segment of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Focus,
    TransitionCountdown,
    Break,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerState {
    Idle,
    /// A phase is counting down and ends at `ends_at`.
    Running {
        phase: Phase,
        ends_at: Instant,
    },
    /// Focus or break paused with `remaining` time left.
    Paused {
        phase: Phase,
        remaining: Duration,
    },
    /// The user paused during the transition countdown and must choose to
    /// continue the countdown or end the session.
    CountdownPausedDecision {
        remaining: Duration,
    },
    /// The break finished or was skipped; asks whether to start another cycle.
    AwaitingDecision,
    /// The user declined to continue; the session is saved or discarded next.
    SaveOrDiscard,
    Ended,
}

/// A focus or break interval that has ended, as recorded for history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IntervalKind {
    Focus,
    Break,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IntervalOutcome {
    /// Ran until its deadline.
    Completed,
    /// Stopped before its deadline: the break was skipped, or the session was
    /// ended early.
    Skipped,
}

/// An ended interval. `elapsed` is the measured active time: pauses are
/// excluded, and time spent before a reset is discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntervalRecord {
    pub kind: IntervalKind,
    pub started_at: Instant,
    pub ended_at: Instant,
    pub elapsed: Duration,
    pub outcome: IntervalOutcome,
}

/// The interval in progress while in Focus or Break (running or paused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActiveInterval {
    kind: IntervalKind,
    started_at: Instant,
    elapsed: Duration,
    running_since: Option<Instant>,
}

/// Where an interrupted session stands, enough to rebuild it after a restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResumePhase {
    Focus,
    Break,
    /// The transition countdown, running or paused for a decision.
    Countdown,
    AwaitingDecision,
    SaveOrDiscard,
}

/// A point a session can be resumed from (see [`Timer::resume_point`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumePoint {
    pub config: TimeBlockConfig,
    pub phase: ResumePhase,
    /// Time left in the focus, break or countdown; zero otherwise.
    pub remaining: Duration,
    pub completed_cycles: u32,
    /// Measured time already spent in the current focus or break.
    pub active_elapsed: Duration,
    /// When the current focus or break started.
    pub active_started_at: Option<Instant>,
}

/// Side effects the domain asks the application to perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerEffect {
    /// A focus interval elapsed: notify the user and play a sound.
    FocusCompleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerError {
    /// `command` is not allowed in the timer's current `state`.
    InvalidCommand {
        command: &'static str,
        state: &'static str,
    },
}

impl fmt::Display for TimerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCommand { command, state } => {
                write!(f, "Cannot {command} while the timer is {state}.")
            }
        }
    }
}

impl From<TimerError> for AppError {
    fn from(error: TimerError) -> Self {
        AppError::validation("timer.invalid_command", error.to_string())
    }
}

/// One study session's timer: the configuration it runs plus its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    config: Option<TimeBlockConfig>,
    state: TimerState,
    completed_cycles: u32,
    intervals: Vec<IntervalRecord>,
    active: Option<ActiveInterval>,
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer {
    pub fn new() -> Self {
        Self {
            config: None,
            state: TimerState::Idle,
            completed_cycles: 0,
            intervals: Vec::new(),
            active: None,
        }
    }

    /// Where the session stands at `now`, or `None` when there is no session
    /// to resume (idle or ended).
    pub fn resume_point(&self, now: Instant) -> Option<ResumePoint> {
        let (phase, remaining) = match self.state {
            TimerState::Idle | TimerState::Ended => return None,
            TimerState::Running { phase, ends_at } => {
                (resume_phase(phase), ends_at.saturating_duration_since(now))
            }
            TimerState::Paused { phase, remaining } => (resume_phase(phase), remaining),
            TimerState::CountdownPausedDecision { remaining } => {
                (ResumePhase::Countdown, remaining)
            }
            TimerState::AwaitingDecision => (ResumePhase::AwaitingDecision, Duration::ZERO),
            TimerState::SaveOrDiscard => (ResumePhase::SaveOrDiscard, Duration::ZERO),
        };
        let active_elapsed = self.active.map_or(Duration::ZERO, |active| {
            active.elapsed
                + active
                    .running_since
                    .map_or(Duration::ZERO, |since| now.saturating_duration_since(since))
        });
        Some(ResumePoint {
            config: self.config.clone()?,
            phase,
            remaining,
            completed_cycles: self.completed_cycles,
            active_elapsed,
            active_started_at: self.active.map(|active| active.started_at),
        })
    }

    /// Rebuilds a session from a resume point. Focus and break come back
    /// paused, and a countdown comes back as the continue-or-end decision, so
    /// nothing runs until the user acts. The interval log starts empty; earlier
    /// intervals are kept by the caller.
    pub fn restored(point: ResumePoint, now: Instant) -> Self {
        let interval = |kind| ActiveInterval {
            kind,
            started_at: now,
            elapsed: point.active_elapsed,
            running_since: None,
        };
        let (state, active) = match point.phase {
            ResumePhase::Focus => (
                TimerState::Paused {
                    phase: Phase::Focus,
                    remaining: point.remaining,
                },
                Some(interval(IntervalKind::Focus)),
            ),
            ResumePhase::Break => (
                TimerState::Paused {
                    phase: Phase::Break,
                    remaining: point.remaining,
                },
                Some(interval(IntervalKind::Break)),
            ),
            ResumePhase::Countdown => (
                TimerState::CountdownPausedDecision {
                    remaining: point.remaining,
                },
                None,
            ),
            ResumePhase::AwaitingDecision => (TimerState::AwaitingDecision, None),
            ResumePhase::SaveOrDiscard => (TimerState::SaveOrDiscard, None),
        };
        Self {
            config: Some(point.config),
            state,
            completed_cycles: point.completed_cycles,
            intervals: Vec::new(),
            active,
        }
    }

    /// Focus and break intervals that have ended, oldest first.
    pub fn intervals(&self) -> &[IntervalRecord] {
        &self.intervals
    }

    pub fn state(&self) -> &TimerState {
        &self.state
    }

    pub fn config(&self) -> Option<&TimeBlockConfig> {
        self.config.as_ref()
    }

    /// Cycles whose break finished or was skipped.
    pub fn completed_cycles(&self) -> u32 {
        self.completed_cycles
    }

    /// A session counts as completed after at least one full focus/break cycle.
    /// A cycle whose break was skipped counts as completed (decision Q4).
    pub fn is_completed(&self) -> bool {
        self.completed_cycles >= 1
    }

    /// Time left in the current timed phase, or `None` when nothing is timed.
    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        match self.state {
            TimerState::Running { ends_at, .. } => Some(ends_at.saturating_duration_since(now)),
            TimerState::Paused { remaining, .. }
            | TimerState::CountdownPausedDecision { remaining } => Some(remaining),
            _ => None,
        }
    }

    /// Idle → Focus.
    pub fn start(&mut self, config: TimeBlockConfig, now: Instant) -> Result<(), TimerError> {
        self.require(matches!(self.state, TimerState::Idle), "start")?;
        let focus = focus_duration(&config);
        self.config = Some(config);
        self.state = TimerState::Running {
            phase: Phase::Focus,
            ends_at: now + focus,
        };
        self.begin_interval(IntervalKind::Focus, now);
        Ok(())
    }

    /// Applies every deadline at or before `now`. Each following phase starts at
    /// the previous deadline, not at `now`, so a late call still ends in the
    /// correct state. Does nothing unless a phase is running.
    pub fn advance(&mut self, now: Instant) -> Vec<TimerEffect> {
        let mut effects = Vec::new();
        while let TimerState::Running { phase, ends_at } = self.state {
            if now < ends_at {
                break;
            }
            self.state = match phase {
                Phase::Focus => {
                    effects.push(TimerEffect::FocusCompleted);
                    self.end_interval(ends_at, IntervalOutcome::Completed);
                    TimerState::Running {
                        phase: Phase::TransitionCountdown,
                        ends_at: ends_at + TRANSITION_COUNTDOWN,
                    }
                }
                Phase::TransitionCountdown => {
                    self.begin_interval(IntervalKind::Break, ends_at);
                    TimerState::Running {
                        phase: Phase::Break,
                        ends_at: ends_at + self.break_duration(),
                    }
                }
                Phase::Break => {
                    self.end_interval(ends_at, IntervalOutcome::Completed);
                    self.completed_cycles += 1;
                    TimerState::AwaitingDecision
                }
            };
        }
        effects
    }

    /// Focus/Break → Paused; TransitionCountdown → CountdownPausedDecision.
    pub fn pause(&mut self, now: Instant) -> Result<(), TimerError> {
        let TimerState::Running { phase, ends_at } = self.state else {
            return Err(self.invalid("pause"));
        };
        let remaining = ends_at.saturating_duration_since(now);
        self.stop_clock(now);
        self.state = match phase {
            Phase::TransitionCountdown => TimerState::CountdownPausedDecision { remaining },
            Phase::Focus | Phase::Break => TimerState::Paused { phase, remaining },
        };
        Ok(())
    }

    /// Paused → Running, continuing from the remaining time.
    pub fn resume(&mut self, now: Instant) -> Result<(), TimerError> {
        let TimerState::Paused { phase, remaining } = self.state else {
            return Err(self.invalid("resume"));
        };
        self.state = TimerState::Running {
            phase,
            ends_at: now + remaining,
        };
        if let Some(active) = &mut self.active {
            active.running_since = Some(now);
        }
        Ok(())
    }

    /// Continue after pausing the countdown: resume it with its remaining time
    /// (decision Q3).
    pub fn countdown_continue(&mut self, now: Instant) -> Result<(), TimerError> {
        let TimerState::CountdownPausedDecision { remaining } = self.state else {
            return Err(self.invalid("continue the countdown"));
        };
        self.state = TimerState::Running {
            phase: Phase::TransitionCountdown,
            ends_at: now + remaining,
        };
        Ok(())
    }

    /// End the session after pausing the countdown: go to SaveOrDiscard.
    pub fn countdown_end(&mut self) -> Result<(), TimerError> {
        self.require(
            matches!(self.state, TimerState::CountdownPausedDecision { .. }),
            "end from the countdown",
        )?;
        self.state = TimerState::SaveOrDiscard;
        Ok(())
    }

    /// Ends the session early from a running or paused Focus, Break or
    /// countdown: the current interval is recorded with the time spent so far
    /// as stopped early, and the timer waits for the save-or-discard choice.
    /// An unfinished break does not complete its cycle.
    pub fn stop(&mut self, now: Instant) -> Result<(), TimerError> {
        self.require(
            matches!(
                self.state,
                TimerState::Running { .. } | TimerState::Paused { .. }
            ),
            "end the session",
        )?;
        self.end_interval(now, IntervalOutcome::Skipped);
        self.state = TimerState::SaveOrDiscard;
        Ok(())
    }

    /// Restarts the current Focus or Break interval at its full duration,
    /// keeping it paused if it was paused. Not allowed during the transition
    /// countdown (decision Q5) or outside a timed interval.
    pub fn reset(&mut self, now: Instant) -> Result<(), TimerError> {
        let (phase, paused) = match self.state {
            TimerState::Running {
                phase: phase @ (Phase::Focus | Phase::Break),
                ..
            } => (phase, false),
            TimerState::Paused { phase, .. } => (phase, true),
            _ => return Err(self.invalid("reset")),
        };
        let full = match phase {
            Phase::Focus => self.focus_duration(),
            _ => self.break_duration(),
        };
        self.state = if paused {
            TimerState::Paused {
                phase,
                remaining: full,
            }
        } else {
            TimerState::Running {
                phase,
                ends_at: now + full,
            }
        };
        // The interval starts over: time spent before the reset is discarded.
        if let Some(active) = &mut self.active {
            active.started_at = now;
            active.elapsed = Duration::ZERO;
            active.running_since = (!paused).then_some(now);
        }
        Ok(())
    }

    /// Break (running or paused) → AwaitingDecision. The cycle counts as
    /// completed (decision Q4).
    pub fn skip_break(&mut self, now: Instant) -> Result<(), TimerError> {
        let in_break = matches!(
            self.state,
            TimerState::Running {
                phase: Phase::Break,
                ..
            } | TimerState::Paused {
                phase: Phase::Break,
                ..
            }
        );
        self.require(in_break, "skip the break")?;
        self.end_interval(now, IntervalOutcome::Skipped);
        self.completed_cycles += 1;
        self.state = TimerState::AwaitingDecision;
        Ok(())
    }

    /// AwaitingDecision → Focus, reusing the original durations.
    pub fn continue_session(&mut self, now: Instant) -> Result<(), TimerError> {
        self.require(
            matches!(self.state, TimerState::AwaitingDecision),
            "continue the session",
        )?;
        self.state = TimerState::Running {
            phase: Phase::Focus,
            ends_at: now + self.focus_duration(),
        };
        self.begin_interval(IntervalKind::Focus, now);
        Ok(())
    }

    /// AwaitingDecision → SaveOrDiscard.
    pub fn decline(&mut self) -> Result<(), TimerError> {
        self.require(
            matches!(self.state, TimerState::AwaitingDecision),
            "decline to continue",
        )?;
        self.state = TimerState::SaveOrDiscard;
        Ok(())
    }

    /// Fails unless the timer is waiting for the save-or-discard choice.
    pub fn require_save_or_discard(&self, command: &'static str) -> Result<(), TimerError> {
        self.require(matches!(self.state, TimerState::SaveOrDiscard), command)
    }

    /// SaveOrDiscard → Ended, once the save or discard choice has been handled.
    pub fn finish(&mut self) -> Result<(), TimerError> {
        self.require(
            matches!(self.state, TimerState::SaveOrDiscard),
            "finish the session",
        )?;
        self.state = TimerState::Ended;
        Ok(())
    }

    fn begin_interval(&mut self, kind: IntervalKind, at: Instant) {
        self.active = Some(ActiveInterval {
            kind,
            started_at: at,
            elapsed: Duration::ZERO,
            running_since: Some(at),
        });
    }

    /// Adds the running stretch, if any, to the active interval's elapsed time.
    fn stop_clock(&mut self, at: Instant) {
        if let Some(active) = &mut self.active {
            if let Some(since) = active.running_since.take() {
                active.elapsed += at.saturating_duration_since(since);
            }
        }
    }

    fn end_interval(&mut self, at: Instant, outcome: IntervalOutcome) {
        self.stop_clock(at);
        if let Some(active) = self.active.take() {
            self.intervals.push(IntervalRecord {
                kind: active.kind,
                started_at: active.started_at,
                ended_at: at,
                elapsed: active.elapsed,
                outcome,
            });
        }
    }

    fn require(&self, allowed: bool, command: &'static str) -> Result<(), TimerError> {
        if allowed {
            Ok(())
        } else {
            Err(self.invalid(command))
        }
    }

    fn invalid(&self, command: &'static str) -> TimerError {
        TimerError::InvalidCommand {
            command,
            state: state_name(&self.state),
        }
    }

    fn started_config(&self) -> &TimeBlockConfig {
        self.config
            .as_ref()
            .expect("a timer outside Idle always has a configuration")
    }

    fn focus_duration(&self) -> Duration {
        focus_duration(self.started_config())
    }

    fn break_duration(&self) -> Duration {
        Duration::from_secs(u64::from(self.started_config().break_seconds()))
    }
}

fn resume_phase(phase: Phase) -> ResumePhase {
    match phase {
        Phase::Focus => ResumePhase::Focus,
        Phase::Break => ResumePhase::Break,
        Phase::TransitionCountdown => ResumePhase::Countdown,
    }
}

fn focus_duration(config: &TimeBlockConfig) -> Duration {
    Duration::from_secs(u64::from(config.focus_seconds()))
}

fn state_name(state: &TimerState) -> &'static str {
    match state {
        TimerState::Idle => "idle",
        TimerState::Running {
            phase: Phase::Focus,
            ..
        } => "in focus",
        TimerState::Running {
            phase: Phase::TransitionCountdown,
            ..
        } => "in the transition countdown",
        TimerState::Running {
            phase: Phase::Break,
            ..
        } => "on a break",
        TimerState::Paused { .. } => "paused",
        TimerState::CountdownPausedDecision { .. } => "waiting for a countdown decision",
        TimerState::AwaitingDecision => "waiting for a continue decision",
        TimerState::SaveOrDiscard => "waiting to save or discard",
        TimerState::Ended => "ended",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::presets::domain::ConfigSource;

    const FOCUS: Duration = Duration::from_secs(50 * 60);
    const BREAK: Duration = Duration::from_secs(10 * 60);
    const SEC: Duration = Duration::from_secs(1);

    fn config() -> TimeBlockConfig {
        TimeBlockConfig::new("Math Study", 50 * 60, 10 * 60, ConfigSource::User).unwrap()
    }

    fn started(t0: Instant) -> Timer {
        let mut timer = Timer::new();
        timer.start(config(), t0).unwrap();
        timer
    }

    /// Instant at which the break of the first cycle starts.
    fn break_start(t0: Instant) -> Instant {
        t0 + FOCUS + TRANSITION_COUNTDOWN
    }

    fn in_countdown(t0: Instant) -> Timer {
        let mut timer = started(t0);
        timer.advance(t0 + FOCUS);
        timer
    }

    fn in_break(t0: Instant) -> Timer {
        let mut timer = started(t0);
        timer.advance(break_start(t0));
        timer
    }

    fn awaiting_decision(t0: Instant) -> Timer {
        let mut timer = started(t0);
        timer.advance(break_start(t0) + BREAK);
        timer
    }

    // P03-T01 — state model and start

    #[test]
    fn start_enters_focus_with_full_duration() {
        let t0 = Instant::now();
        let timer = started(t0);

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Focus,
                ends_at: t0 + FOCUS
            }
        );
        assert_eq!(timer.remaining(t0), Some(FOCUS));
        assert_eq!(timer.config(), Some(&config()));
        assert_eq!(timer.completed_cycles(), 0);
    }

    #[test]
    fn new_timer_is_idle_with_nothing_remaining() {
        let timer = Timer::new();

        assert_eq!(timer.state(), &TimerState::Idle);
        assert_eq!(timer.remaining(Instant::now()), None);
        assert_eq!(timer.config(), None);
    }

    #[test]
    fn start_rejected_when_not_idle() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        let before = timer.clone();

        let result = timer.start(config(), t0 + SEC);

        assert!(matches!(
            result,
            Err(TimerError::InvalidCommand {
                command: "start",
                ..
            })
        ));
        assert_eq!(timer, before);
    }

    // P03-T02 — elapsed-time evaluation and automatic transitions

    #[test]
    fn advance_before_deadline_keeps_state() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        let before = timer.clone();

        let effects = timer.advance(t0 + FOCUS - SEC);

        assert!(effects.is_empty());
        assert_eq!(timer, before);
        assert_eq!(timer.remaining(t0 + FOCUS - SEC), Some(SEC));
    }

    #[test]
    fn focus_elapsed_enters_countdown() {
        let t0 = Instant::now();
        let mut timer = started(t0);

        timer.advance(t0 + FOCUS);

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::TransitionCountdown,
                ends_at: t0 + FOCUS + TRANSITION_COUNTDOWN
            }
        );
    }

    #[test]
    fn countdown_is_ten_seconds() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);

        assert_eq!(TRANSITION_COUNTDOWN, Duration::from_secs(10));
        assert_eq!(timer.remaining(t0 + FOCUS), Some(Duration::from_secs(10)));
        timer.advance(t0 + FOCUS + Duration::from_secs(9));
        assert!(matches!(
            timer.state(),
            TimerState::Running {
                phase: Phase::TransitionCountdown,
                ..
            }
        ));
    }

    #[test]
    fn countdown_elapsed_enters_break() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);

        timer.advance(break_start(t0));

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Break,
                ends_at: break_start(t0) + BREAK
            }
        );
    }

    #[test]
    fn break_elapsed_enters_awaiting_decision() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);

        timer.advance(break_start(t0) + BREAK);

        assert_eq!(timer.state(), &TimerState::AwaitingDecision);
        assert_eq!(timer.completed_cycles(), 1);
        assert_eq!(timer.remaining(break_start(t0) + BREAK), None);
    }

    #[test]
    fn late_advance_skips_through_multiple_deadlines() {
        let t0 = Instant::now();
        let mut timer = started(t0);

        // One call lands mid-break, long after focus and the countdown ended.
        let effects = timer.advance(break_start(t0) + Duration::from_secs(60));

        assert_eq!(effects, vec![TimerEffect::FocusCompleted]);
        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Break,
                ends_at: break_start(t0) + BREAK
            }
        );
        // Remaining time is measured from the real deadline, not from the call.
        assert_eq!(
            timer.remaining(break_start(t0) + Duration::from_secs(60)),
            Some(BREAK - Duration::from_secs(60))
        );
    }

    #[test]
    fn focus_completed_effect_emitted_once() {
        let t0 = Instant::now();
        let mut timer = started(t0);

        let first = timer.advance(t0 + FOCUS);
        let second = timer.advance(t0 + FOCUS + SEC);
        let third = timer.advance(break_start(t0) + BREAK);

        assert_eq!(first, vec![TimerEffect::FocusCompleted]);
        assert!(second.is_empty());
        assert!(third.is_empty());
    }

    // P03-T03 — pause and resume

    #[test]
    fn pause_freezes_remaining_time() {
        let t0 = Instant::now();
        let mut timer = started(t0);

        timer.pause(t0 + Duration::from_secs(100)).unwrap();
        let effects = timer.advance(t0 + FOCUS + Duration::from_secs(3600));

        assert!(effects.is_empty());
        assert_eq!(
            timer.state(),
            &TimerState::Paused {
                phase: Phase::Focus,
                remaining: FOCUS - Duration::from_secs(100)
            }
        );
        assert_eq!(
            timer.remaining(t0 + FOCUS + Duration::from_secs(3600)),
            Some(FOCUS - Duration::from_secs(100))
        );
    }

    #[test]
    fn resume_continues_from_remaining() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        timer.pause(t0 + Duration::from_secs(100)).unwrap();
        let resumed_at = t0 + Duration::from_secs(5000);

        timer.resume(resumed_at).unwrap();

        let expected_end = resumed_at + FOCUS - Duration::from_secs(100);
        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Focus,
                ends_at: expected_end
            }
        );
        timer.advance(expected_end - SEC);
        assert!(matches!(
            timer.state(),
            TimerState::Running {
                phase: Phase::Focus,
                ..
            }
        ));
        timer.advance(expected_end);
        assert!(matches!(
            timer.state(),
            TimerState::Running {
                phase: Phase::TransitionCountdown,
                ..
            }
        ));
    }

    #[test]
    fn pause_and_resume_work_during_break() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);

        timer.pause(break_start(t0) + SEC).unwrap();
        assert_eq!(
            timer.state(),
            &TimerState::Paused {
                phase: Phase::Break,
                remaining: BREAK - SEC
            }
        );
        timer
            .resume(break_start(t0) + Duration::from_secs(30))
            .unwrap();
        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Break,
                ends_at: break_start(t0) + Duration::from_secs(30) + BREAK - SEC
            }
        );
    }

    #[test]
    fn double_pause_rejected() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        timer.pause(t0 + SEC).unwrap();
        let before = timer.clone();

        let result = timer.pause(t0 + 2 * SEC);

        assert!(matches!(
            result,
            Err(TimerError::InvalidCommand {
                command: "pause",
                state: "paused"
            })
        ));
        assert_eq!(timer, before);
    }

    #[test]
    fn resume_when_running_rejected() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        let before = timer.clone();

        let result = timer.resume(t0 + SEC);

        assert!(matches!(
            result,
            Err(TimerError::InvalidCommand {
                command: "resume",
                ..
            })
        ));
        assert_eq!(timer, before);
    }

    // P03-T04 — pause during the transition countdown

    #[test]
    fn pause_in_countdown_requires_decision() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);

        timer.pause(t0 + FOCUS + Duration::from_secs(4)).unwrap();

        assert_eq!(
            timer.state(),
            &TimerState::CountdownPausedDecision {
                remaining: Duration::from_secs(6)
            }
        );
        // A plain resume is not the way out of the decision.
        assert!(timer.resume(t0 + FOCUS + Duration::from_secs(5)).is_err());
    }

    #[test]
    fn countdown_continue_resumes_remaining() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);
        timer.pause(t0 + FOCUS + Duration::from_secs(4)).unwrap();
        let continued_at = t0 + FOCUS + Duration::from_secs(120);

        timer.countdown_continue(continued_at).unwrap();

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::TransitionCountdown,
                ends_at: continued_at + Duration::from_secs(6)
            }
        );
        timer.advance(continued_at + Duration::from_secs(6));
        assert!(matches!(
            timer.state(),
            TimerState::Running {
                phase: Phase::Break,
                ..
            }
        ));
    }

    #[test]
    fn countdown_end_goes_to_save_or_discard() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);
        timer.pause(t0 + FOCUS + SEC).unwrap();

        timer.countdown_end().unwrap();

        assert_eq!(timer.state(), &TimerState::SaveOrDiscard);
        assert!(!timer.is_completed());
    }

    #[test]
    fn advance_ignored_while_countdown_decision_pending() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);
        timer.pause(t0 + FOCUS + Duration::from_secs(4)).unwrap();
        let before = timer.clone();

        let effects = timer.advance(t0 + FOCUS + Duration::from_secs(3600));

        assert!(effects.is_empty());
        assert_eq!(timer, before);
    }

    // P03-T05 — reset the current interval

    #[test]
    fn reset_restarts_focus_interval() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        let reset_at = t0 + Duration::from_secs(1200);

        timer.reset(reset_at).unwrap();

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Focus,
                ends_at: reset_at + FOCUS
            }
        );
    }

    #[test]
    fn reset_restarts_break_interval() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);
        let reset_at = break_start(t0) + Duration::from_secs(300);

        timer.reset(reset_at).unwrap();

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Break,
                ends_at: reset_at + BREAK
            }
        );
    }

    #[test]
    fn reset_keeps_completed_cycles() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);
        let second_cycle = break_start(t0) + BREAK;
        timer.continue_session(second_cycle).unwrap();

        timer.reset(second_cycle + Duration::from_secs(60)).unwrap();

        assert_eq!(timer.completed_cycles(), 1);
        assert!(timer.is_completed());
    }

    #[test]
    fn reset_while_paused_restores_full_duration() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        timer.pause(t0 + Duration::from_secs(600)).unwrap();

        timer.reset(t0 + Duration::from_secs(700)).unwrap();

        assert_eq!(
            timer.state(),
            &TimerState::Paused {
                phase: Phase::Focus,
                remaining: FOCUS
            }
        );
    }

    #[test]
    fn reset_rejected_during_countdown() {
        let t0 = Instant::now();
        let mut running = in_countdown(t0);
        let before = running.clone();

        assert!(running.reset(t0 + FOCUS + SEC).is_err());
        assert_eq!(running, before);

        let mut paused = in_countdown(t0);
        paused.pause(t0 + FOCUS + SEC).unwrap();
        let before = paused.clone();
        assert!(paused.reset(t0 + FOCUS + 2 * SEC).is_err());
        assert_eq!(paused, before);
    }

    #[test]
    fn reset_rejected_when_idle() {
        let mut timer = Timer::new();

        let result = timer.reset(Instant::now());

        assert!(matches!(
            result,
            Err(TimerError::InvalidCommand {
                command: "reset",
                state: "idle"
            })
        ));
        assert_eq!(timer, Timer::new());
    }

    // P03-T06 — skip break

    #[test]
    fn skip_break_enters_awaiting_decision() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);

        timer.skip_break(break_start(t0) + SEC).unwrap();

        assert_eq!(timer.state(), &TimerState::AwaitingDecision);
    }

    #[test]
    fn skip_break_from_paused_break() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);
        timer.pause(break_start(t0) + SEC).unwrap();

        timer.skip_break(break_start(t0) + SEC).unwrap();

        assert_eq!(timer.state(), &TimerState::AwaitingDecision);
    }

    #[test]
    fn skip_break_rejected_during_focus() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        let before = timer.clone();

        assert!(timer.skip_break(t0 + SEC).is_err());
        assert_eq!(timer, before);

        let mut countdown = in_countdown(t0);
        let before = countdown.clone();
        assert!(countdown.skip_break(t0 + FOCUS + SEC).is_err());
        assert_eq!(countdown, before);
    }

    // P03-T07 — continue/decline and completion tracking

    #[test]
    fn continue_starts_new_cycle_with_original_durations() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);
        let second_cycle = break_start(t0) + BREAK + Duration::from_secs(45);

        timer.continue_session(second_cycle).unwrap();

        assert_eq!(
            timer.state(),
            &TimerState::Running {
                phase: Phase::Focus,
                ends_at: second_cycle + FOCUS
            }
        );
        let effects = timer.advance(second_cycle + FOCUS + TRANSITION_COUNTDOWN);
        assert_eq!(effects, vec![TimerEffect::FocusCompleted]);
        assert_eq!(
            timer.remaining(second_cycle + FOCUS + TRANSITION_COUNTDOWN),
            Some(BREAK)
        );
        timer.advance(second_cycle + FOCUS + TRANSITION_COUNTDOWN + BREAK);
        assert_eq!(timer.completed_cycles(), 2);
    }

    #[test]
    fn decline_enters_save_or_discard() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);

        timer.decline().unwrap();

        assert_eq!(timer.state(), &TimerState::SaveOrDiscard);
        timer.finish().unwrap();
        assert_eq!(timer.state(), &TimerState::Ended);
    }

    #[test]
    fn ending_during_first_focus_is_not_completed() {
        let t0 = Instant::now();
        let timer = started(t0);

        assert!(!timer.is_completed());
        assert_eq!(timer.completed_cycles(), 0);
    }

    #[test]
    fn ending_from_first_countdown_is_not_completed() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);
        timer.pause(t0 + FOCUS + SEC).unwrap();
        timer.countdown_end().unwrap();
        timer.finish().unwrap();

        assert_eq!(timer.state(), &TimerState::Ended);
        assert!(!timer.is_completed());
    }

    #[test]
    fn full_cycle_marks_completed() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);

        timer.decline().unwrap();

        assert!(timer.is_completed());
        assert_eq!(timer.completed_cycles(), 1);
    }

    #[test]
    fn skipped_break_cycle_completion() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);

        timer.skip_break(break_start(t0) + SEC).unwrap();
        timer.decline().unwrap();

        // Decision Q4: a cycle whose break was skipped counts as completed.
        assert!(timer.is_completed());
        assert_eq!(timer.completed_cycles(), 1);
    }

    // P03-T08 — invalid and repeated commands

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Command {
        Start,
        Pause,
        Resume,
        Reset,
        SkipBreak,
        CountdownContinue,
        CountdownEnd,
        ContinueSession,
        Decline,
        Finish,
    }

    const ALL_COMMANDS: [Command; 10] = [
        Command::Start,
        Command::Pause,
        Command::Resume,
        Command::Reset,
        Command::SkipBreak,
        Command::CountdownContinue,
        Command::CountdownEnd,
        Command::ContinueSession,
        Command::Decline,
        Command::Finish,
    ];

    fn apply(timer: &mut Timer, command: Command, now: Instant) -> Result<(), TimerError> {
        match command {
            Command::Start => timer.start(config(), now),
            Command::Pause => timer.pause(now),
            Command::Resume => timer.resume(now),
            Command::Reset => timer.reset(now),
            Command::SkipBreak => timer.skip_break(now),
            Command::CountdownContinue => timer.countdown_continue(now),
            Command::CountdownEnd => timer.countdown_end(),
            Command::ContinueSession => timer.continue_session(now),
            Command::Decline => timer.decline(),
            Command::Finish => timer.finish(),
        }
    }

    /// Every reachable state, the instant to issue commands at, and the
    /// commands the documents allow in it.
    fn state_table(t0: Instant) -> Vec<(&'static str, Timer, Instant, Vec<Command>)> {
        use Command::*;

        let focus_at = t0 + SEC;
        let countdown_at = t0 + FOCUS + SEC;
        let break_at = break_start(t0) + SEC;
        let decision_at = break_start(t0) + BREAK + SEC;

        let mut focus_paused = started(t0);
        focus_paused.pause(focus_at).unwrap();
        let mut countdown_decision = in_countdown(t0);
        countdown_decision.pause(countdown_at).unwrap();
        let mut break_paused = in_break(t0);
        break_paused.pause(break_at).unwrap();
        let mut save_or_discard = awaiting_decision(t0);
        save_or_discard.decline().unwrap();
        let mut ended = save_or_discard.clone();
        ended.finish().unwrap();

        vec![
            ("idle", Timer::new(), t0, vec![Start]),
            ("focus", started(t0), focus_at, vec![Pause, Reset]),
            ("focus paused", focus_paused, focus_at, vec![Resume, Reset]),
            ("countdown", in_countdown(t0), countdown_at, vec![Pause]),
            (
                "countdown decision",
                countdown_decision,
                countdown_at,
                vec![CountdownContinue, CountdownEnd],
            ),
            (
                "break",
                in_break(t0),
                break_at,
                vec![Pause, Reset, SkipBreak],
            ),
            (
                "break paused",
                break_paused,
                break_at,
                vec![Resume, Reset, SkipBreak],
            ),
            (
                "awaiting decision",
                awaiting_decision(t0),
                decision_at,
                vec![ContinueSession, Decline],
            ),
            (
                "save or discard",
                save_or_discard,
                decision_at,
                vec![Finish],
            ),
            ("ended", ended, decision_at, vec![]),
        ]
    }

    #[test]
    fn invalid_commands_do_not_mutate_state() {
        let t0 = Instant::now();

        for (name, timer, now, allowed) in state_table(t0) {
            for command in ALL_COMMANDS {
                let mut candidate = timer.clone();
                let result = apply(&mut candidate, command, now);

                if allowed.contains(&command) {
                    assert!(result.is_ok(), "{command:?} should be allowed in {name}");
                } else {
                    assert!(
                        matches!(result, Err(TimerError::InvalidCommand { .. })),
                        "{command:?} should be rejected in {name}"
                    );
                    assert_eq!(candidate, timer, "{command:?} mutated {name}");
                }
            }
        }
    }

    #[test]
    fn repeated_continue_is_rejected() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);
        let now = break_start(t0) + BREAK;
        timer.continue_session(now).unwrap();
        let before = timer.clone();

        let result = timer.continue_session(now + SEC);

        assert!(matches!(
            result,
            Err(TimerError::InvalidCommand {
                command: "continue the session",
                state: "in focus"
            })
        ));
        assert_eq!(timer, before);
    }

    // P09 — interval log

    fn log(timer: &Timer) -> Vec<(IntervalKind, Duration, IntervalOutcome)> {
        timer
            .intervals()
            .iter()
            .map(|i| (i.kind, i.elapsed, i.outcome))
            .collect()
    }

    #[test]
    fn interval_log_records_completed_focus_and_break() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);

        assert_eq!(
            log(&timer),
            vec![
                (IntervalKind::Focus, FOCUS, IntervalOutcome::Completed),
                (IntervalKind::Break, BREAK, IntervalOutcome::Completed),
            ]
        );
        let focus = timer.intervals()[0];
        assert_eq!((focus.started_at, focus.ended_at), (t0, t0 + FOCUS));
        let brk = timer.intervals()[1];
        assert_eq!(
            (brk.started_at, brk.ended_at),
            (break_start(t0), break_start(t0) + BREAK)
        );
        // The countdown is not an interval.
        timer.decline().unwrap();
        assert_eq!(timer.intervals().len(), 2);
    }

    #[test]
    fn pauses_are_excluded_from_measured_time() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        timer.pause(t0 + 100 * SEC).unwrap();
        timer.resume(t0 + 400 * SEC).unwrap();

        timer.advance(t0 + 300 * SEC + FOCUS);

        assert_eq!(
            log(&timer)[0],
            (IntervalKind::Focus, FOCUS, IntervalOutcome::Completed)
        );
        assert_eq!(timer.intervals()[0].ended_at, t0 + 300 * SEC + FOCUS);
    }

    #[test]
    fn skipped_break_records_partial_time() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);

        timer.skip_break(break_start(t0) + 90 * SEC).unwrap();

        assert_eq!(
            log(&timer)[1],
            (IntervalKind::Break, 90 * SEC, IntervalOutcome::Skipped)
        );
    }

    #[test]
    fn skipping_a_paused_break_does_not_count_the_pause() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);
        timer.pause(break_start(t0) + 30 * SEC).unwrap();

        timer.skip_break(break_start(t0) + 500 * SEC).unwrap();

        assert_eq!(log(&timer)[1].1, 30 * SEC);
    }

    #[test]
    fn reset_discards_time_already_spent() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        timer.reset(t0 + 600 * SEC).unwrap();

        timer.advance(t0 + 600 * SEC + FOCUS);

        // Only the full focus after the reset counts, and it starts at the reset.
        assert_eq!(log(&timer)[0].1, FOCUS);
        assert_eq!(timer.intervals()[0].started_at, t0 + 600 * SEC);
    }

    #[test]
    fn reset_while_paused_discards_time_and_stays_paused() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);
        timer.pause(break_start(t0) + 120 * SEC).unwrap();
        timer.reset(break_start(t0) + 200 * SEC).unwrap();
        timer.resume(break_start(t0) + 300 * SEC).unwrap();

        timer.skip_break(break_start(t0) + 330 * SEC).unwrap();

        // 120s before the reset are dropped; the paused gap never counts.
        assert_eq!(log(&timer)[1].1, 30 * SEC);
        assert_eq!(timer.intervals()[1].started_at, break_start(t0) + 200 * SEC);
    }

    #[test]
    fn continue_starts_a_new_focus_interval() {
        let t0 = Instant::now();
        let mut timer = awaiting_decision(t0);
        let second = break_start(t0) + BREAK + 5 * SEC;
        timer.continue_session(second).unwrap();

        timer.advance(second + FOCUS);

        assert_eq!(timer.intervals().len(), 3);
        assert_eq!(timer.intervals()[2].kind, IntervalKind::Focus);
        assert_eq!(timer.intervals()[2].started_at, second);
    }

    #[test]
    fn late_advance_records_intervals_at_their_deadlines() {
        let t0 = Instant::now();
        let mut timer = started(t0);

        timer.advance(break_start(t0) + BREAK + 3600 * SEC);

        assert_eq!(
            log(&timer),
            vec![
                (IntervalKind::Focus, FOCUS, IntervalOutcome::Completed),
                (IntervalKind::Break, BREAK, IntervalOutcome::Completed),
            ]
        );
    }

    // P10 — resume points

    #[test]
    fn idle_and_ended_have_no_resume_point() {
        let t0 = Instant::now();
        assert_eq!(Timer::new().resume_point(t0), None);

        let mut ended = awaiting_decision(t0);
        ended.decline().unwrap();
        ended.finish().unwrap();
        assert_eq!(ended.resume_point(t0), None);
    }

    #[test]
    fn running_focus_resumes_paused_with_remaining_and_spent_time() {
        let t0 = Instant::now();
        let timer = started(t0);
        let now = t0 + 600 * SEC;

        let point = timer.resume_point(now).unwrap();
        assert_eq!(point.phase, ResumePhase::Focus);
        assert_eq!(point.remaining, FOCUS - 600 * SEC);
        assert_eq!(point.active_elapsed, 600 * SEC);
        assert_eq!(point.active_started_at, Some(t0));

        let later = Instant::now() + 7200 * SEC;
        let mut restored = Timer::restored(point, later);
        assert_eq!(
            restored.state(),
            &TimerState::Paused {
                phase: Phase::Focus,
                remaining: FOCUS - 600 * SEC
            }
        );
        // Nothing runs until the user resumes.
        assert!(restored.advance(later + FOCUS).is_empty());

        restored.resume(later + FOCUS).unwrap();
        let effects = restored.advance(later + FOCUS + FOCUS - 600 * SEC);
        assert_eq!(effects, vec![TimerEffect::FocusCompleted]);
        // The interval keeps the 600s spent before the restart.
        assert_eq!(restored.intervals()[0].elapsed, FOCUS);
    }

    #[test]
    fn paused_break_resumes_paused() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);
        timer.pause(break_start(t0) + 60 * SEC).unwrap();

        let point = timer.resume_point(break_start(t0) + 900 * SEC).unwrap();

        assert_eq!(point.phase, ResumePhase::Break);
        assert_eq!(point.remaining, BREAK - 60 * SEC);
        assert_eq!(point.active_elapsed, 60 * SEC);
        assert_eq!(point.completed_cycles, 0);
    }

    #[test]
    fn running_countdown_resumes_as_decision() {
        let t0 = Instant::now();
        let timer = in_countdown(t0);

        let point = timer.resume_point(t0 + FOCUS + 3 * SEC).unwrap();
        let restored = Timer::restored(point, Instant::now());

        assert_eq!(
            restored.state(),
            &TimerState::CountdownPausedDecision { remaining: 7 * SEC }
        );
    }

    #[test]
    fn decision_states_resume_as_is() {
        let t0 = Instant::now();
        let awaiting = awaiting_decision(t0);
        let mut deciding = awaiting.clone();
        deciding.decline().unwrap();

        for (timer, expected) in [
            (awaiting, TimerState::AwaitingDecision),
            (deciding, TimerState::SaveOrDiscard),
        ] {
            let point = timer.resume_point(t0).unwrap();
            assert_eq!(point.completed_cycles, 1);
            let restored = Timer::restored(point, Instant::now());
            assert_eq!(restored.state(), &expected);
            assert!(restored.is_completed());
        }
    }

    #[test]
    fn invalid_command_maps_to_app_error() {
        let error = TimerError::InvalidCommand {
            command: "pause",
            state: "idle",
        };

        let app_error: AppError = error.into();

        assert_eq!(app_error.code(), "timer.invalid_command");
        assert_eq!(
            app_error.to_string(),
            "Cannot pause while the timer is idle."
        );
    }

    // Ending a session early

    #[test]
    fn stop_during_focus_records_partial_focus() {
        let t0 = Instant::now();
        let mut timer = started(t0);

        timer.stop(t0 + 300 * SEC).unwrap();

        assert_eq!(timer.state(), &TimerState::SaveOrDiscard);
        assert_eq!(
            log(&timer),
            vec![(IntervalKind::Focus, 300 * SEC, IntervalOutcome::Skipped)]
        );
        assert!(!timer.is_completed());
    }

    #[test]
    fn stop_while_paused_excludes_the_pause() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        timer.pause(t0 + 120 * SEC).unwrap();

        timer.stop(t0 + 900 * SEC).unwrap();

        assert_eq!(timer.state(), &TimerState::SaveOrDiscard);
        assert_eq!(log(&timer)[0].1, 120 * SEC);
    }

    #[test]
    fn stop_during_countdown_keeps_the_completed_focus() {
        let t0 = Instant::now();
        let mut timer = in_countdown(t0);

        timer.stop(t0 + FOCUS + 3 * SEC).unwrap();

        assert_eq!(timer.state(), &TimerState::SaveOrDiscard);
        assert_eq!(
            log(&timer),
            vec![(IntervalKind::Focus, FOCUS, IntervalOutcome::Completed)]
        );
    }

    #[test]
    fn stop_during_break_does_not_complete_the_cycle() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);

        timer.stop(break_start(t0) + 60 * SEC).unwrap();

        assert_eq!(timer.state(), &TimerState::SaveOrDiscard);
        assert_eq!(
            log(&timer)[1],
            (IntervalKind::Break, 60 * SEC, IntervalOutcome::Skipped)
        );
        assert_eq!(timer.completed_cycles(), 0);
    }

    #[test]
    fn stop_rejected_outside_a_timed_phase() {
        let t0 = Instant::now();
        let mut idle = Timer::new();
        assert!(idle.stop(t0).is_err());

        let mut waiting = awaiting_decision(t0);
        assert!(waiting.stop(break_start(t0) + BREAK).is_err());
        assert_eq!(waiting.state(), &TimerState::AwaitingDecision);
    }
}
