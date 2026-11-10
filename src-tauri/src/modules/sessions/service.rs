//! Ending a session: save it to history or discard it.

use rusqlite::Connection;

use super::repository;
use crate::modules::timer::service::{Clock, TimerService, TimerUpdate};
use crate::shared::error::AppError;

/// Saves the ended session, then returns the timer to idle. If saving fails,
/// the timer stays in the save-or-discard step so the user can retry.
pub fn save_session<C: Clock>(
    timer: &mut TimerService<C>,
    connection: &mut Connection,
) -> Result<TimerUpdate, AppError> {
    let record = timer.session_record()?;
    repository::save(connection, &record)?;
    timer.finish_session()
}

/// Drops the ended session without writing anything.
pub fn discard_session<C: Clock>(timer: &mut TimerService<C>) -> Result<TimerUpdate, AppError> {
    timer.finish_session()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::infrastructure::database::open_in_memory;
    use crate::modules::timer::domain::TRANSITION_COUNTDOWN;
    use crate::modules::timer::service::TimerStatus;
    use crate::modules::timer::service::testing::FakeClock;

    const SEC: Duration = Duration::from_secs(1);

    fn session_count(connection: &Connection) -> i64 {
        connection
            .query_row("SELECT count(*) FROM study_sessions", [], |row| row.get(0))
            .unwrap()
    }

    /// Runs one full 20s/10s cycle with a 5s pause in focus, then declines.
    fn ended_full_cycle() -> (TimerService<FakeClock>, FakeClock) {
        let clock = FakeClock::new();
        let mut timer = TimerService::new(clock.clone());
        timer.start("Math Study", 20, 10).unwrap();
        clock.advance(5 * SEC);
        timer.pause().unwrap();
        clock.advance(5 * SEC);
        timer.resume().unwrap();
        clock.advance(15 * SEC + TRANSITION_COUNTDOWN + 10 * SEC);
        timer.state();
        timer.end_session().unwrap();
        (timer, clock)
    }

    #[test]
    fn save_persists_one_session() {
        let (mut timer, _clock) = ended_full_cycle();
        let mut connection = open_in_memory();

        let update = save_session(&mut timer, &mut connection).unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::Idle);
        assert_eq!(session_count(&connection), 1);
        let stored = repository::get(&connection, 1).unwrap();
        assert_eq!(stored.status, "completed");
        assert_eq!(stored.name, "Math Study");
        assert_eq!(stored.started_at, "2026-11-10T08:00:00Z");
        // 25s focus (incl. 5s paused) + 10s countdown + 10s break.
        assert_eq!(stored.ended_at, "2026-11-10T08:00:45Z");
        assert_eq!(
            stored.intervals,
            vec![
                (
                    "focus".to_owned(),
                    "2026-11-10T08:00:00Z".to_owned(),
                    "2026-11-10T08:00:25Z".to_owned(),
                    20,
                    "completed".to_owned(),
                ),
                (
                    "break".to_owned(),
                    "2026-11-10T08:00:35Z".to_owned(),
                    "2026-11-10T08:00:45Z".to_owned(),
                    10,
                    "completed".to_owned(),
                ),
            ]
        );
    }

    #[test]
    fn incomplete_session_is_saved_as_incomplete() {
        let clock = FakeClock::new();
        let mut timer = TimerService::new(clock.clone());
        timer.start("Math Study", 20, 10).unwrap();
        clock.advance(20 * SEC + 2 * SEC);
        timer.pause().unwrap();
        timer.end_session().unwrap();
        let mut connection = open_in_memory();

        save_session(&mut timer, &mut connection).unwrap();

        let stored = repository::get(&connection, 1).unwrap();
        assert_eq!(stored.status, "incomplete");
        assert_eq!(stored.intervals.len(), 1);
    }

    #[test]
    fn session_started_from_preset_keeps_its_id() {
        let clock = FakeClock::new();
        let mut timer = TimerService::new(clock.clone());
        let mut connection = open_in_memory();
        let classic = crate::modules::presets::service::load(&connection, 1).unwrap();
        timer.start_preset(1, classic).unwrap();
        clock.advance(Duration::from_secs(1500) + TRANSITION_COUNTDOWN);
        timer.state();
        timer.skip_break().unwrap();
        timer.end_session().unwrap();

        save_session(&mut timer, &mut connection).unwrap();

        let stored = repository::get(&connection, 1).unwrap();
        assert_eq!(stored.config_id, Some(1));
        assert_eq!(stored.status, "completed");
        assert_eq!(stored.intervals[1].4, "skipped");
    }

    #[test]
    fn snapshot_cleared_after_save_or_discard() {
        use crate::modules::timer::service::Persist;

        for save in [true, false] {
            let (mut timer, _clock) = ended_full_cycle();
            let mut connection = open_in_memory();
            assert!(matches!(timer.persistence(), Some(Persist::Save(_))));

            if save {
                save_session(&mut timer, &mut connection).unwrap();
            } else {
                discard_session(&mut timer).unwrap();
            }

            assert_eq!(timer.persistence(), Some(Persist::Clear), "save = {save}");
        }
    }

    #[test]
    fn discard_persists_nothing() {
        let (mut timer, _clock) = ended_full_cycle();
        let connection = open_in_memory();

        let update = discard_session(&mut timer).unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::Idle);
        assert_eq!(session_count(&connection), 0);
    }

    #[test]
    fn save_rejected_outside_save_or_discard() {
        let clock = FakeClock::new();
        let mut timer = TimerService::new(clock.clone());
        let mut connection = open_in_memory();

        // Idle.
        assert_eq!(
            save_session(&mut timer, &mut connection)
                .unwrap_err()
                .code(),
            "timer.invalid_command"
        );
        // Running.
        timer.start("Math Study", 20, 10).unwrap();
        assert_eq!(
            save_session(&mut timer, &mut connection)
                .unwrap_err()
                .code(),
            "timer.invalid_command"
        );
        assert_eq!(
            discard_session(&mut timer).unwrap_err().code(),
            "timer.invalid_command"
        );

        assert_eq!(session_count(&connection), 0);
        assert_eq!(timer.state().snapshot.status, TimerStatus::Running);
    }

    #[test]
    fn failed_save_keeps_the_choice_open() {
        let (mut timer, _clock) = ended_full_cycle();
        let mut connection = open_in_memory();
        connection
            .execute_batch(
                "CREATE TRIGGER fail_sessions BEFORE INSERT ON study_sessions
                 BEGIN SELECT RAISE(ABORT, 'simulated failure'); END;",
            )
            .unwrap();

        assert!(save_session(&mut timer, &mut connection).is_err());

        assert_eq!(timer.state().snapshot.status, TimerStatus::SaveOrDiscard);
        assert!(discard_session(&mut timer).is_ok());
    }

    #[test]
    fn a_new_session_can_start_after_saving() {
        let (mut timer, _clock) = ended_full_cycle();
        let mut connection = open_in_memory();
        save_session(&mut timer, &mut connection).unwrap();

        let update = timer.start("Physics", 30, 10).unwrap();

        assert_eq!(update.snapshot.status, TimerStatus::Running);
        assert_eq!(update.snapshot.completed_cycles, 0);
    }
}
