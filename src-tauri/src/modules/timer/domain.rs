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
        }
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
                    TimerState::Running {
                        phase: Phase::TransitionCountdown,
                        ends_at: ends_at + TRANSITION_COUNTDOWN,
                    }
                }
                Phase::TransitionCountdown => TimerState::Running {
                    phase: Phase::Break,
                    ends_at: ends_at + self.break_duration(),
                },
                Phase::Break => {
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
        Ok(())
    }

    /// Break (running or paused) → AwaitingDecision. The cycle counts as
    /// completed (decision Q4).
    pub fn skip_break(&mut self) -> Result<(), TimerError> {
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

    /// SaveOrDiscard → Ended, once the save or discard choice has been handled.
    pub fn finish(&mut self) -> Result<(), TimerError> {
        self.require(
            matches!(self.state, TimerState::SaveOrDiscard),
            "finish the session",
        )?;
        self.state = TimerState::Ended;
        Ok(())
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

        timer.skip_break().unwrap();

        assert_eq!(timer.state(), &TimerState::AwaitingDecision);
    }

    #[test]
    fn skip_break_from_paused_break() {
        let t0 = Instant::now();
        let mut timer = in_break(t0);
        timer.pause(break_start(t0) + SEC).unwrap();

        timer.skip_break().unwrap();

        assert_eq!(timer.state(), &TimerState::AwaitingDecision);
    }

    #[test]
    fn skip_break_rejected_during_focus() {
        let t0 = Instant::now();
        let mut timer = started(t0);
        let before = timer.clone();

        assert!(timer.skip_break().is_err());
        assert_eq!(timer, before);

        let mut countdown = in_countdown(t0);
        let before = countdown.clone();
        assert!(countdown.skip_break().is_err());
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

        timer.skip_break().unwrap();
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
            Command::SkipBreak => timer.skip_break(),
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
}
