//! Timer orchestration: owns the domain [`Timer`], reads the clock, applies
//! overdue deadlines before every command, and builds snapshots for the UI.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::domain::{
    IntervalKind, IntervalOutcome, Phase, ResumePhase, ResumePoint, Timer, TimerEffect, TimerError,
    TimerState,
};
use crate::modules::presets::domain::{ConfigSource, TimeBlockConfig};
use crate::shared::error::AppError;
use crate::shared::time;

/// Event carrying a [`TimerSnapshot`] whenever the timer should be re-rendered.
pub const STATE_EVENT: &str = "timer://state";

/// While a phase is running, publish at least this often.
const HEARTBEAT: Duration = Duration::from_secs(1);

/// While a phase is running, persist the active session at least this often,
/// so a crash loses at most this much progress.
const PERSIST_INTERVAL: Duration = Duration::from_secs(15);

/// Version of the stored [`ActiveSession`] document.
const ACTIVE_SESSION_VERSION: u32 = 1;

/// Time source. A trait so tests can control time without sleeping.
/// `now` is monotonic and drives the timer; `wall_now` is only used to stamp
/// persisted records.
pub trait Clock: Send {
    fn now(&self) -> Instant;
    fn wall_now(&self) -> SystemTime;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn wall_now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// A finished session ready to be saved: configuration snapshot, UTC
/// timestamps, completion, and its measured intervals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub preset_id: Option<i64>,
    pub name: String,
    pub focus_seconds: u32,
    pub break_seconds: u32,
    pub started_at: String,
    pub ended_at: String,
    pub completed: bool,
    pub intervals: Vec<IntervalRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IntervalRow {
    pub kind: IntervalKind,
    pub started_at: String,
    pub ended_at: String,
    pub elapsed_seconds: u64,
    pub outcome: IntervalOutcome,
}

/// An in-progress session as persisted, so it can be resumed after Kryzag
/// closes. Wall-clock text is only used to keep the session's history accurate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActiveSession {
    pub version: u32,
    pub preset_id: Option<i64>,
    pub name: String,
    pub focus_seconds: u32,
    pub break_seconds: u32,
    pub source: ConfigSource,
    pub phase: ResumePhase,
    pub remaining_ms: u64,
    pub completed_cycles: u32,
    pub active_elapsed_ms: u64,
    pub active_started_at: Option<String>,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub intervals: Vec<IntervalRow>,
    pub saved_at: String,
}

/// What the runtime should do with the stored active session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Persist {
    Save(ActiveSession),
    Clear,
}

/// Summary of a resumable session for the launch prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingSession {
    pub name: String,
    pub phase: ResumePhase,
    pub remaining_ms: u64,
    pub completed_cycles: u32,
}

impl From<&ActiveSession> for PendingSession {
    fn from(session: &ActiveSession) -> Self {
        Self {
            name: session.name.clone(),
            phase: session.phase,
            remaining_ms: session.remaining_ms,
            completed_cycles: session.completed_cycles,
        }
    }
}

/// Status, phase, cycles, and (when not running) remaining time: a change in
/// any of these means the stored active session is out of date.
type PersistKey = (TimerStatus, Option<Phase>, u32, Option<u64>);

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
    /// The saved preset the session started from, if any.
    preset_id: Option<i64>,
    /// Monotonic and wall-clock time captured together at session start (or
    /// restore), used to turn monotonic instants into UTC timestamps.
    anchor: Option<(Instant, SystemTime)>,
    /// When the session started, as UTC text.
    started_at: Option<String>,
    /// When the user ended the session, as UTC text.
    ended_at: Option<String>,
    /// Intervals that ended before a restore, already converted to UTC text.
    restored_intervals: Vec<IntervalRow>,
    /// Original start of the interval that was in progress at restore.
    restored_active_started_at: Option<String>,
    /// What was last persisted, and when.
    last_persisted: (PersistKey, Instant),
}

impl<C: Clock> TimerService<C> {
    pub fn new(clock: C) -> Self {
        let now = clock.now();
        Self {
            timer: Timer::new(),
            clock,
            pending_effects: Vec::new(),
            last_published: None,
            preset_id: None,
            anchor: None,
            started_at: None,
            ended_at: None,
            restored_intervals: Vec::new(),
            restored_active_started_at: None,
            // Starting idle counts as already persisted, so launching the app
            // never clears a session waiting to be resumed.
            last_persisted: ((TimerStatus::Idle, None, 0, None), now),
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

    /// Starts a session from an already validated configuration.
    pub fn start_config(&mut self, config: TimeBlockConfig) -> Result<TimerUpdate, AppError> {
        self.begin(config, None)
    }

    /// Starts a session from a saved preset, remembering its id for history.
    pub fn start_preset(
        &mut self,
        preset_id: i64,
        config: TimeBlockConfig,
    ) -> Result<TimerUpdate, AppError> {
        self.begin(config, Some(preset_id))
    }

    fn begin(
        &mut self,
        config: TimeBlockConfig,
        preset_id: Option<i64>,
    ) -> Result<TimerUpdate, AppError> {
        let wall = self.clock.wall_now();
        let mut started = None;
        let update = self.command(|timer, now| {
            timer.start(config, now)?;
            started = Some(now);
            Ok(())
        })?;
        self.preset_id = preset_id;
        self.anchor = started.map(|now| (now, wall));
        self.started_at = Some(wall_text(wall));
        self.ended_at = None;
        self.restored_intervals.clear();
        self.restored_active_started_at = None;
        Ok(update)
    }

    pub fn pause(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(Timer::pause)
    }

    pub fn resume(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(Timer::resume)
    }

    pub fn reset(&mut self) -> Result<TimerUpdate, AppError> {
        let update = self.command(Timer::reset)?;
        // The interval restarts now, so its original start no longer applies.
        self.restored_active_started_at = None;
        Ok(update)
    }

    pub fn skip_break(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(Timer::skip_break)
    }

    /// "Continue": resumes a paused countdown, or starts another cycle after a
    /// break.
    pub fn continue_session(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(|timer, now| match timer.state() {
            TimerState::CountdownPausedDecision { .. } => timer.countdown_continue(now),
            _ => timer.continue_session(now),
        })
    }

    /// "End": ends early from a running or paused phase, ends from a paused
    /// countdown, or declines another cycle.
    pub fn end_session(&mut self) -> Result<TimerUpdate, AppError> {
        let update = self.command(|timer, now| match timer.state() {
            TimerState::Running { .. } | TimerState::Paused { .. } => timer.stop(now),
            TimerState::CountdownPausedDecision { .. } => timer.countdown_end(),
            _ => timer.decline(),
        })?;
        self.ended_at = Some(wall_text(self.clock.wall_now()));
        Ok(update)
    }

    /// The domain state, for features that follow the timer (such as music).
    pub fn timer_state(&self) -> &TimerState {
        self.timer.state()
    }

    /// The ended session, ready to save. Only available while the timer waits
    /// for the save-or-discard choice.
    pub fn session_record(&self) -> Result<SessionRecord, AppError> {
        self.timer.require_save_or_discard("save the session")?;
        let config = self
            .timer
            .config()
            .ok_or_else(|| AppError::internal("ended session without a configuration"))?;
        let ended_at = self
            .ended_at
            .clone()
            .ok_or_else(|| AppError::internal("ended session without an end time"))?;
        let started_at = self
            .started_at
            .clone()
            .ok_or_else(|| AppError::internal("ended session without a start time"))?;

        Ok(SessionRecord {
            preset_id: self.preset_id,
            name: config.name().to_owned(),
            focus_seconds: config.focus_seconds(),
            break_seconds: config.break_seconds(),
            started_at,
            ended_at,
            completed: self.timer.is_completed(),
            intervals: self.interval_rows(),
        })
    }

    /// Every ended interval as UTC rows: those from before a restore, then the
    /// ones recorded since.
    fn interval_rows(&self) -> Vec<IntervalRow> {
        let mut rows = self.restored_intervals.clone();
        for (index, interval) in self.timer.intervals().iter().enumerate() {
            let started_at = match (&self.restored_active_started_at, index) {
                (Some(original), 0) => original.clone(),
                _ => self.instant_text(interval.started_at),
            };
            rows.push(IntervalRow {
                kind: interval.kind,
                started_at,
                ended_at: self.instant_text(interval.ended_at),
                elapsed_seconds: interval.elapsed.as_secs(),
                outcome: interval.outcome,
            });
        }
        rows
    }

    /// The session in progress; `None` when idle or ended.
    #[cfg(test)]
    pub fn active_session(&mut self) -> Option<ActiveSession> {
        let now = self.catch_up();
        self.active_session_at(now)
    }

    fn active_session_at(&self, now: Instant) -> Option<ActiveSession> {
        let point = self.timer.resume_point(now)?;
        let active_started_at = match (&self.restored_active_started_at, self.timer.intervals()) {
            (Some(original), []) => Some(original.clone()),
            _ => point.active_started_at.map(|at| self.instant_text(at)),
        };
        Some(ActiveSession {
            version: ACTIVE_SESSION_VERSION,
            preset_id: self.preset_id,
            name: point.config.name().to_owned(),
            focus_seconds: point.config.focus_seconds(),
            break_seconds: point.config.break_seconds(),
            source: point.config.source(),
            phase: point.phase,
            remaining_ms: millis(point.remaining),
            completed_cycles: point.completed_cycles,
            active_elapsed_ms: millis(point.active_elapsed),
            active_started_at,
            started_at: self.started_at.clone()?,
            ended_at: self.ended_at.clone(),
            intervals: self.interval_rows(),
            saved_at: wall_text(self.clock.wall_now()),
        })
    }

    /// Resumes a persisted session. It comes back paused (or at its decision
    /// prompt) with the stored remaining time. Only allowed while idle.
    pub fn restore(&mut self, saved: ActiveSession) -> Result<TimerUpdate, AppError> {
        let now = self.catch_up();
        if !matches!(self.timer.state(), TimerState::Idle) {
            return Err(TimerError::InvalidCommand {
                command: "resume a previous session",
                state: "not idle",
            }
            .into());
        }
        if saved.version != ACTIVE_SESSION_VERSION {
            return Err(AppError::validation(
                "active_session.unsupported",
                "The previous session was saved by another version of Kryzag.",
            ));
        }
        let config = TimeBlockConfig::new(
            &saved.name,
            saved.focus_seconds,
            saved.break_seconds,
            saved.source,
        )?;
        let point = ResumePoint {
            config,
            phase: saved.phase,
            remaining: Duration::from_millis(saved.remaining_ms),
            completed_cycles: saved.completed_cycles,
            active_elapsed: Duration::from_millis(saved.active_elapsed_ms),
            active_started_at: None,
        };
        self.timer = Timer::restored(point, now);
        self.preset_id = saved.preset_id;
        self.anchor = Some((now, self.clock.wall_now()));
        self.started_at = Some(saved.started_at);
        self.ended_at = saved.ended_at;
        self.restored_intervals = saved.intervals;
        self.restored_active_started_at = saved.active_started_at;
        Ok(self.update(now))
    }

    /// Whether the stored active session needs updating: when the status,
    /// phase, cycles or paused time changed, or periodically while running.
    /// Returns `None` when the stored copy is still current.
    pub fn persistence(&mut self) -> Option<Persist> {
        let now = self.catch_up();
        let key = self.persist_key(now);
        let (last_key, last_at) = self.last_persisted;
        let running = key.0 == TimerStatus::Running;
        let due = key != last_key || (running && now.duration_since(last_at) >= PERSIST_INTERVAL);
        if !due {
            return None;
        }
        self.last_persisted = (key, now);
        Some(self.persist_now_at(now))
    }

    /// The current active session to store (or a clear when there is none),
    /// regardless of whether it changed. Used when the window closes.
    pub fn persist_now(&mut self) -> Persist {
        let now = self.catch_up();
        self.last_persisted = (self.persist_key(now), now);
        self.persist_now_at(now)
    }

    fn persist_now_at(&self, now: Instant) -> Persist {
        match self.active_session_at(now) {
            Some(session) => Persist::Save(session),
            None => Persist::Clear,
        }
    }

    fn persist_key(&self, now: Instant) -> PersistKey {
        let snapshot = self.snapshot(now);
        let remaining = match snapshot.status {
            TimerStatus::Running => None,
            _ => snapshot.remaining_ms,
        };
        (
            snapshot.status,
            snapshot.phase,
            snapshot.completed_cycles,
            remaining,
        )
    }

    /// Ends the save-or-discard step (after saving, or to discard) and returns
    /// to an idle timer ready for a new session.
    pub fn finish_session(&mut self) -> Result<TimerUpdate, AppError> {
        self.command(|timer, _| timer.finish())?;
        debug_assert_eq!(self.timer.state(), &TimerState::Ended);
        self.timer = Timer::new();
        self.preset_id = None;
        self.anchor = None;
        self.started_at = None;
        self.ended_at = None;
        self.restored_intervals.clear();
        self.restored_active_started_at = None;
        let now = self.clock.now();
        Ok(self.update(now))
    }

    /// Converts a monotonic instant from this session into UTC text.
    fn instant_text(&self, at: Instant) -> String {
        let wall = match self.anchor {
            Some((anchor_at, anchor_wall)) => match at.checked_duration_since(anchor_at) {
                Some(after) => anchor_wall + after,
                None => anchor_wall - anchor_at.duration_since(at),
            },
            None => self.clock.wall_now(),
        };
        wall_text(wall)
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
            remaining_ms: self.timer.remaining(now).map(millis),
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

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn wall_text(wall: SystemTime) -> String {
    let seconds = wall
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    time::format_utc(seconds)
}

#[cfg(test)]
pub(crate) mod testing {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use super::Clock;

    /// Wall-clock reading at a FakeClock's creation: 2026-11-10T08:00:00Z.
    pub(crate) const FAKE_WALL_START: u64 = 1_794_297_600;

    /// Clock that only moves when a test advances it. Monotonic and wall time
    /// move together.
    #[derive(Clone)]
    pub(crate) struct FakeClock(Arc<Mutex<(Instant, SystemTime)>>);

    impl FakeClock {
        pub(crate) fn new() -> Self {
            let wall = UNIX_EPOCH + Duration::from_secs(FAKE_WALL_START);
            Self(Arc::new(Mutex::new((Instant::now(), wall))))
        }

        pub(crate) fn advance(&self, by: Duration) {
            let mut times = self.0.lock().unwrap();
            times.0 += by;
            times.1 += by;
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            self.0.lock().unwrap().0
        }

        fn wall_now(&self) -> SystemTime {
            self.0.lock().unwrap().1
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
    fn end_during_focus_offers_save_with_partial_time() {
        let (mut service, clock) = started();
        clock.advance(Duration::from_secs(7));

        let update = service.end_session().unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::SaveOrDiscard);
        let record = service.session_record().unwrap();
        assert!(!record.completed);
        assert_eq!(record.ended_at, "2026-11-10T08:00:07Z");
        assert_eq!(record.intervals.len(), 1);
        assert_eq!(record.intervals[0].elapsed_seconds, 7);
        assert_eq!(record.intervals[0].outcome, IntervalOutcome::Skipped);
    }

    #[test]
    fn end_while_paused_offers_save() {
        let (mut service, clock) = started();
        clock.advance(Duration::from_secs(4));
        service.pause().unwrap();
        clock.advance(Duration::from_secs(60));

        let update = service.end_session().unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::SaveOrDiscard);
        assert_eq!(
            service.session_record().unwrap().intervals[0].elapsed_seconds,
            4
        );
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

#[cfg(test)]
mod persistence_tests {
    use super::testing::FakeClock;
    use super::*;

    const SEC: Duration = Duration::from_secs(1);

    fn started() -> (TimerService<FakeClock>, FakeClock) {
        let clock = FakeClock::new();
        let mut service = TimerService::new(clock.clone());
        service.start("Math Study", 20, 10).unwrap();
        (service, clock)
    }

    fn saved(persist: Option<Persist>) -> ActiveSession {
        match persist {
            Some(Persist::Save(session)) => session,
            other => panic!("expected a save, got {other:?}"),
        }
    }

    #[test]
    fn startup_idle_does_not_clear_snapshot() {
        let mut service = TimerService::new(FakeClock::new());

        // A stored session from a previous run must survive until the user
        // chooses; an idle timer at launch writes nothing.
        assert_eq!(service.persistence(), None);
    }

    #[test]
    fn snapshot_written_on_transition() {
        let (mut service, clock) = started();

        let first = saved(service.persistence());
        assert_eq!(first.phase, ResumePhase::Focus);
        assert_eq!(first.remaining_ms, 20_000);
        assert_eq!(service.persistence(), None, "nothing changed");

        clock.advance(4 * SEC);
        service.pause().unwrap();
        let paused = saved(service.persistence());
        assert_eq!(paused.remaining_ms, 16_000);
        assert_eq!(paused.active_elapsed_ms, 4_000);

        service.reset().unwrap();
        let reset = saved(service.persistence());
        assert_eq!(
            reset.remaining_ms, 20_000,
            "reset while paused is persisted"
        );

        service.resume().unwrap();
        clock.advance(20 * SEC);
        let countdown = saved(service.persistence());
        assert_eq!(countdown.phase, ResumePhase::Countdown);
        assert_eq!(countdown.intervals.len(), 1);
    }

    #[test]
    fn running_session_is_persisted_periodically() {
        let (mut service, clock) = started();
        service.persistence();

        clock.advance(14 * SEC);
        assert_eq!(service.persistence(), None);
        clock.advance(SEC);
        assert_eq!(saved(service.persistence()).remaining_ms, 5_000);
    }

    #[test]
    fn stored_snapshot_matches_in_memory_state() {
        let (mut service, clock) = started();
        clock.advance(7 * SEC);
        service.pause().unwrap();

        let session = saved(service.persistence());
        let snapshot = service.state().snapshot;

        assert_eq!(session.name, "Math Study");
        assert_eq!((session.focus_seconds, session.break_seconds), (20, 10));
        assert_eq!(Some(session.remaining_ms), snapshot.remaining_ms);
        assert_eq!(session.completed_cycles, snapshot.completed_cycles);
        assert_eq!(session.started_at, "2026-11-10T08:00:00Z");
        assert_eq!(
            session.active_started_at.as_deref(),
            Some("2026-11-10T08:00:00Z")
        );
    }

    #[test]
    fn restore_returns_paused_state_with_remaining_time() {
        let (mut service, clock) = started();
        clock.advance(7 * SEC);
        let session = service.active_session().unwrap();

        // A new process later on.
        let later = FakeClock::new();
        later.advance(3600 * SEC);
        let mut restored = TimerService::new(later.clone());
        let update = restored.restore(session).unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::Paused);
        assert_eq!(update.snapshot.phase, Some(Phase::Focus));
        assert_eq!(update.snapshot.remaining_ms, Some(13_000));
        assert_eq!(update.snapshot.config.unwrap().name, "Math Study");

        // It stays paused until the user resumes.
        later.advance(60 * SEC);
        assert_eq!(restored.state().snapshot.remaining_ms, Some(13_000));
        restored.resume().unwrap();
        later.advance(13 * SEC);
        assert_eq!(
            restored.state().snapshot.phase,
            Some(Phase::TransitionCountdown)
        );
    }

    #[test]
    fn restored_session_keeps_its_history_when_saved() {
        let (mut service, clock) = started();
        // Focus 20s, countdown 10s, then 3s into the break, then Kryzag closes.
        clock.advance(20 * SEC + 10 * SEC + 3 * SEC);
        let session = service.active_session().unwrap();
        assert_eq!(session.phase, ResumePhase::Break);
        assert_eq!(session.active_elapsed_ms, 3_000);

        let later = FakeClock::new();
        later.advance(3600 * SEC); // reopened an hour later
        let mut restored = TimerService::new(later.clone());
        restored.restore(session).unwrap();
        restored.resume().unwrap();
        later.advance(7 * SEC);
        restored.state();
        restored.end_session().unwrap();

        let record = restored.session_record().unwrap();
        assert!(record.completed);
        assert_eq!(record.started_at, "2026-11-10T08:00:00Z");
        assert_eq!(record.ended_at, "2026-11-10T09:00:07Z");
        let rows: Vec<_> = record
            .intervals
            .iter()
            .map(|row| {
                (
                    row.kind,
                    row.started_at.as_str(),
                    row.ended_at.as_str(),
                    row.elapsed_seconds,
                    row.outcome,
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                (
                    IntervalKind::Focus,
                    "2026-11-10T08:00:00Z",
                    "2026-11-10T08:00:20Z",
                    20,
                    IntervalOutcome::Completed
                ),
                // Original start kept; 3s before the close + 7s after.
                (
                    IntervalKind::Break,
                    "2026-11-10T08:00:30Z",
                    "2026-11-10T09:00:07Z",
                    10,
                    IntervalOutcome::Completed
                ),
            ]
        );
    }

    #[test]
    fn restore_rejected_when_not_idle() {
        let (mut service, _clock) = started();
        let session = service.active_session().unwrap();

        let error = service.restore(session).unwrap_err();

        assert_eq!(error.code(), "timer.invalid_command");
    }

    #[test]
    fn restore_rejects_unsupported_version() {
        let (mut service, _clock) = started();
        let mut session = service.active_session().unwrap();
        session.version = 99;

        let mut fresh = TimerService::new(FakeClock::new());
        assert_eq!(
            fresh.restore(session).unwrap_err().code(),
            "active_session.unsupported"
        );
        assert_eq!(fresh.state().snapshot.status, TimerStatus::Idle);
    }

    #[test]
    fn persist_now_clears_when_idle() {
        let mut service = TimerService::new(FakeClock::new());

        assert_eq!(service.persist_now(), Persist::Clear);
    }
}
