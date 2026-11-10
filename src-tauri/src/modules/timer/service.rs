//! Timer orchestration: owns the domain [`Timer`], reads the clock, applies
//! overdue deadlines before every command, and builds snapshots for the UI.

use std::time::{Duration, Instant};

use serde::Serialize;

use super::domain::{Phase, Timer, TimerEffect, TimerError, TimerState};
use crate::modules::presets::domain::{ConfigSource, TimeBlockConfig};
use crate::shared::error::AppError;

/// Event carrying a [`TimerSnapshot`] whenever the timer should be re-rendered.
pub const STATE_EVENT: &str = "timer://state";

/// While a phase is running, publish at least this often.
const HEARTBEAT: Duration = Duration::from_secs(1);

/// Monotonic time source. A trait so tests can control time without sleeping.
pub trait Clock: Send {
    fn now(&self) -> Instant;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerStatus {
    Idle,
    Running,
    Paused,
    CountdownDecision,
    AwaitingDecision,
    SaveOrDiscard,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigView {
    pub name: String,
    pub focus_seconds: u32,
    pub break_seconds: u32,
}

/// Serializable view of the timer for the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSnapshot {
    pub status: TimerStatus,
    pub phase: Option<Phase>,
    pub remaining_ms: Option<u64>,
    pub completed_cycles: u32,
    pub completed: bool,
    pub config: Option<ConfigView>,
}

/// A snapshot plus any domain effects produced since the last update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerUpdate {
    pub snapshot: TimerSnapshot,
    pub effects: Vec<TimerEffect>,
}

pub struct TimerService<C: Clock> {
    timer: Timer,
    clock: C,
    /// Effects not yet handed out, kept so a rejected command cannot drop them.
    pending_effects: Vec<TimerEffect>,
    /// Status, phase and time of the last snapshot published by [`Self::tick`].
    last_published: Option<(TimerStatus, Option<Phase>, Instant)>,
}

impl<C: Clock> TimerService<C> {
    pub fn new(clock: C) -> Self {
        Self {
            timer: Timer::new(),
            clock,
            pending_effects: Vec::new(),
            last_published: None,
        }
    }

    pub fn state(&mut self) -> TimerUpdate {
        let now = self.catch_up();
        self.update(now)
    }

    pub fn start(
        &mut self,
        name: &str,
        focus_seconds: u32,
        break_seconds: u32,
    ) -> Result<TimerUpdate, AppError> {
        let config = TimeBlockConfig::new(name, focus_seconds, break_seconds, ConfigSource::User)?;
        self.start_config(config)
    }

    /// Starts a session from an already validated configuration, such as a
    /// saved preset.
    pub fn start_config(&mut self, config: TimeBlockConfig) -> Result<TimerUpdate, AppError> {
        self.command(|timer, now| timer.start(config, now))
    }

    pub fn pause(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(Timer::pause)
    }

    pub fn resume(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(Timer::resume)
    }

    pub fn reset(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(Timer::reset)
    }

    pub fn skip_break(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(|timer, _| timer.skip_break())
    }

    /// "Continue": resumes a paused countdown, or starts another cycle after a
    /// break.
    pub fn continue_session(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(|timer, now| match timer.state() {
            TimerState::CountdownPausedDecision { .. } => timer.countdown_continue(now),
            _ => timer.continue_session(now),
        })
    }

    /// "End": ends from a paused countdown, or declines another cycle.
    pub fn end_session(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(|timer, _| match timer.state() {
            TimerState::CountdownPausedDecision { .. } => timer.countdown_end(),
            _ => timer.decline(),
        })
    }

    /// Called periodically by the runtime. Returns an update to publish when the
    /// status or phase changed, when effects are pending, or as a heartbeat
    /// while running. Returns `None` otherwise.
    pub fn tick(&mut self) -> Option<TimerUpdate> {
        let now = self.catch_up();
        let update = self.update(now);
        let status = update.snapshot.status;
        let phase = update.snapshot.phase;

        let should_publish = match self.last_published {
            None => true,
            Some((last_status, last_phase, at)) => {
                !update.effects.is_empty()
                    || last_status != status
                    || last_phase != phase
                    || (status == TimerStatus::Running && now.duration_since(at) >= HEARTBEAT)
            }
        };

        if should_publish {
            self.last_published = Some((status, phase, now));
            Some(update)
        } else {
            // Not published: keep the effects for the next update.
            self.pending_effects = update.effects;
            None
        }
    }

    /// Applies overdue deadlines, then runs `command` at the same instant.
    fn command(
        &mut self,
        command: impl FnOnce(&mut Timer, Instant) -> Result<(), TimerError>,
    ) -> Result<TimerUpdate, AppError> {
        let now = self.catch_up();
        command(&mut self.timer, now)?;
        Ok(self.update(now))
    }

    fn catch_up(&mut self) -> Instant {
        let now = self.clock.now();
        let effects = self.timer.advance(now);
        self.pending_effects.extend(effects);
        now
    }

    fn update(&mut self, now: Instant) -> TimerUpdate {
        TimerUpdate {
            snapshot: self.snapshot(now),
            effects: std::mem::take(&mut self.pending_effects),
        }
    }

    fn snapshot(&self, now: Instant) -> TimerSnapshot {
        let (status, phase) = match self.timer.state() {
            TimerState::Idle => (TimerStatus::Idle, None),
            TimerState::Running { phase, .. } => (TimerStatus::Running, Some(*phase)),
            TimerState::Paused { phase, .. } => (TimerStatus::Paused, Some(*phase)),
            TimerState::CountdownPausedDecision { .. } => (
                TimerStatus::CountdownDecision,
                Some(Phase::TransitionCountdown),
            ),
            TimerState::AwaitingDecision => (TimerStatus::AwaitingDecision, None),
            TimerState::SaveOrDiscard => (TimerStatus::SaveOrDiscard, None),
            TimerState::Ended => (TimerStatus::Ended, None),
        };

        TimerSnapshot {
            status,
            phase,
            remaining_ms: self
                .timer
                .remaining(now)
                .map(|left| u64::try_from(left.as_millis()).unwrap_or(u64::MAX)),
            completed_cycles: self.timer.completed_cycles(),
            completed: self.timer.is_completed(),
            config: self.timer.config().map(|config| ConfigView {
                name: config.name().to_owned(),
                focus_seconds: config.focus_seconds(),
                break_seconds: config.break_seconds(),
            }),
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use super::Clock;

    /// Clock that only moves when a test advances it.
    #[derive(Clone)]
    pub(crate) struct FakeClock(Arc<Mutex<Instant>>);

    impl FakeClock {
        pub(crate) fn new() -> Self {
            Self(Arc::new(Mutex::new(Instant::now())))
        }

        pub(crate) fn advance(&self, by: Duration) {
            *self.0.lock().unwrap() += by;
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            *self.0.lock().unwrap()
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::testing::FakeClock;
    use super::*;
    use crate::modules::timer::domain::TRANSITION_COUNTDOWN;

    const FOCUS_S: u32 = 20;
    const BREAK_S: u32 = 10;
    const FOCUS: Duration = Duration::from_secs(FOCUS_S as u64);
    const BREAK: Duration = Duration::from_secs(BREAK_S as u64);

    fn started() -> (TimerService<FakeClock>, FakeClock) {
        let clock = FakeClock::new();
        let mut service = TimerService::new(clock.clone());
        service.start("Math Study", FOCUS_S, BREAK_S).unwrap();
        (service, clock)
    }

    fn error_code(result: Result<TimerUpdate, AppError>) -> &'static str {
        match result {
            Err(error) => error.code(),
            Ok(update) => panic!("expected an error, got {:?}", update.snapshot),
        }
    }

    // P04-T01

    #[test]
    fn service_start_returns_focus_snapshot() {
        let clock = FakeClock::new();
        let mut service = TimerService::new(clock);

        let update = service.start("  Math Study ", FOCUS_S, BREAK_S).unwrap();

        assert_eq!(
            update.snapshot,
            TimerSnapshot {
                status: TimerStatus::Running,
                phase: Some(Phase::Focus),
                remaining_ms: Some(20_000),
                completed_cycles: 0,
                completed: false,
                config: Some(ConfigView {
                    name: "Math Study".to_owned(),
                    focus_seconds: FOCUS_S,
                    break_seconds: BREAK_S,
                }),
            }
        );
        assert!(update.effects.is_empty());
    }

    #[test]
    fn service_start_rejects_invalid_config() {
        let mut service = TimerService::new(FakeClock::new());

        let result = service.start("Even", 600, 600);

        assert_eq!(error_code(result), "config.focus_not_greater_than_break");
        assert_eq!(service.state().snapshot.status, TimerStatus::Idle);
    }

    #[test]
    fn service_advance_uses_injected_clock() {
        let (mut service, clock) = started();

        clock.advance(Duration::from_secs(5));
        assert_eq!(service.state().snapshot.remaining_ms, Some(15_000));

        clock.advance(Duration::from_secs(15));
        let update = service.state();

        assert_eq!(update.snapshot.status, TimerStatus::Running);
        assert_eq!(update.snapshot.phase, Some(Phase::TransitionCountdown));
        assert_eq!(update.snapshot.remaining_ms, Some(10_000));
        assert_eq!(update.effects, vec![TimerEffect::FocusCompleted]);
    }

    #[test]
    fn service_propagates_domain_errors() {
        let mut service = TimerService::new(FakeClock::new());

        assert_eq!(error_code(service.pause()), "timer.invalid_command");
        assert_eq!(error_code(service.skip_break()), "timer.invalid_command");
        assert_eq!(service.state().snapshot.status, TimerStatus::Idle);
    }

    #[test]
    fn service_applies_overdue_deadline_before_command() {
        let (mut service, clock) = started();
        clock.advance(FOCUS + Duration::from_secs(3));

        // Focus ended 3s ago, so this pause lands in the countdown.
        let update = service.pause().unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::CountdownDecision);
        assert_eq!(update.snapshot.remaining_ms, Some(7_000));
        assert_eq!(update.effects, vec![TimerEffect::FocusCompleted]);
    }

    #[test]
    fn effects_kept_when_command_rejected() {
        let (mut service, clock) = started();
        clock.advance(FOCUS);

        // Reset is not allowed in the countdown the catch-up just entered.
        assert_eq!(error_code(service.reset()), "timer.invalid_command");

        assert_eq!(service.state().effects, vec![TimerEffect::FocusCompleted]);
    }

    #[test]
    fn continue_and_end_route_by_state() {
        let (mut service, clock) = started();
        clock.advance(FOCUS + Duration::from_secs(1));
        service.pause().unwrap();

        let resumed = service.continue_session().unwrap();
        assert_eq!(resumed.snapshot.status, TimerStatus::Running);
        assert_eq!(resumed.snapshot.phase, Some(Phase::TransitionCountdown));

        clock.advance(TRANSITION_COUNTDOWN + BREAK);
        assert_eq!(
            service.state().snapshot.status,
            TimerStatus::AwaitingDecision
        );

        let next_cycle = service.continue_session().unwrap();
        assert_eq!(next_cycle.snapshot.phase, Some(Phase::Focus));
        assert_eq!(next_cycle.snapshot.completed_cycles, 1);

        clock.advance(FOCUS + Duration::from_secs(1));
        service.pause().unwrap();
        let ended = service.end_session().unwrap();
        assert_eq!(ended.snapshot.status, TimerStatus::SaveOrDiscard);
        assert!(ended.snapshot.completed);
    }

    #[test]
    fn end_from_awaiting_decision_declines() {
        let (mut service, clock) = started();
        clock.advance(FOCUS + TRANSITION_COUNTDOWN + BREAK);

        let update = service.end_session().unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::SaveOrDiscard);
        assert_eq!(update.snapshot.remaining_ms, None);
    }

    #[test]
    fn snapshot_serializes_camel_case() {
        let (mut service, clock) = started();
        clock.advance(FOCUS + Duration::from_secs(1));
        service.pause().unwrap();

        let value = serde_json::to_value(service.state().snapshot).unwrap();

        assert_eq!(
            value,
            json!({
                "status": "countdownDecision",
                "phase": "transitionCountdown",
                "remainingMs": 9000,
                "completedCycles": 0,
                "completed": false,
                "config": { "name": "Math Study", "focusSeconds": 20, "breakSeconds": 10 }
            })
        );
    }

    #[test]
    fn idle_snapshot_has_nulls() {
        let mut service = TimerService::new(FakeClock::new());

        let value = serde_json::to_value(service.state().snapshot).unwrap();

        assert_eq!(
            value,
            json!({
                "status": "idle",
                "phase": null,
                "remainingMs": null,
                "completedCycles": 0,
                "completed": false,
                "config": null
            })
        );
    }

    // P04-T03

    #[test]
    fn ticker_emits_on_transition_only_once() {
        let (mut service, clock) = started();

        assert!(service.tick().is_some(), "first tick publishes");
        assert!(service.tick().is_none(), "same instant: nothing new");

        clock.advance(Duration::from_millis(500));
        assert!(service.tick().is_none(), "under the heartbeat interval");

        clock.advance(Duration::from_millis(500));
        let heartbeat = service.tick().expect("heartbeat after 1s");
        assert_eq!(heartbeat.snapshot.remaining_ms, Some(19_000));
        assert!(heartbeat.effects.is_empty());

        clock.advance(FOCUS - Duration::from_secs(1));
        let transition = service.tick().expect("focus to countdown");
        assert_eq!(transition.snapshot.phase, Some(Phase::TransitionCountdown));
        assert_eq!(transition.effects, vec![TimerEffect::FocusCompleted]);

        assert!(service.tick().is_none(), "transition published once");
    }

    #[test]
    fn ticker_silent_while_paused() {
        let (mut service, clock) = started();
        service.tick();
        service.pause().unwrap();

        assert!(service.tick().is_some(), "status change publishes");

        clock.advance(Duration::from_secs(30));
        assert!(service.tick().is_none());
        clock.advance(Duration::from_secs(300));
        assert!(service.tick().is_none());
    }

    #[test]
    fn ticker_does_not_drop_effects_from_commands() {
        let (mut service, clock) = started();
        service.tick();
        clock.advance(FOCUS);

        // The command's catch-up produces the effect and returns it.
        let update = service.pause().unwrap();
        assert_eq!(update.effects, vec![TimerEffect::FocusCompleted]);
        // It is not reported a second time.
        let next = service.tick().expect("status changed since last tick");
        assert!(next.effects.is_empty());
    }
}
