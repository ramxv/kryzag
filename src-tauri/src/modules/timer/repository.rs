//! Persistence for the session in progress (`active_session`).

use rusqlite::{Connection, OptionalExtension, params};

use super::service::ActiveSession;
use crate::shared::error::AppError;

pub fn save(connection: &Connection, session: &ActiveSession) -> Result<(), AppError> {
    let json = serde_json::to_string(session).map_err(AppError::internal)?;
    connection
        .execute(
            "INSERT INTO active_session (id, snapshot_json, saved_at) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET snapshot_json = excluded.snapshot_json,
                                            saved_at = excluded.saved_at",
            params![json, session.saved_at],
        )
        .map_err(AppError::internal)?;
    Ok(())
}

pub fn clear(connection: &Connection) -> Result<(), AppError> {
    connection
        .execute("DELETE FROM active_session", [])
        .map_err(AppError::internal)?;
    Ok(())
}

/// The stored session, if any. An unreadable snapshot is logged and deleted,
/// so a corrupt row never blocks starting a new session.
pub fn load(connection: &Connection) -> Result<Option<ActiveSession>, AppError> {
    let json: Option<String> = connection
        .query_row(
            "SELECT snapshot_json FROM active_session WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(AppError::internal)?;
    let Some(json) = json else {
        return Ok(None);
    };
    match serde_json::from_str(&json) {
        Ok(session) => Ok(Some(session)),
        Err(error) => {
            log::error!("discarding unreadable active session: {error}");
            clear(connection)?;
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_in_memory;
    use crate::modules::timer::service::TimerService;
    use crate::modules::timer::service::testing::FakeClock;

    fn running_session() -> ActiveSession {
        let mut timer = TimerService::new(FakeClock::new());
        timer.start("Math Study", 20, 10).unwrap();
        timer.active_session().unwrap()
    }

    #[test]
    fn snapshot_round_trip() {
        let connection = open_in_memory();
        let session = running_session();

        save(&connection, &session).unwrap();

        assert_eq!(load(&connection).unwrap(), Some(session));
    }

    #[test]
    fn save_replaces_the_previous_snapshot() {
        let connection = open_in_memory();
        let first = running_session();
        let mut second = first.clone();
        second.name = "Physics".to_owned();

        save(&connection, &first).unwrap();
        save(&connection, &second).unwrap();

        let rows: i64 = connection
            .query_row("SELECT count(*) FROM active_session", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        assert_eq!(load(&connection).unwrap().unwrap().name, "Physics");
    }

    #[test]
    fn start_new_clears_snapshot() {
        let connection = open_in_memory();
        save(&connection, &running_session()).unwrap();

        clear(&connection).unwrap();

        assert_eq!(load(&connection).unwrap(), None);
    }

    #[test]
    fn corrupt_snapshot_is_discarded_with_logged_error() {
        let connection = open_in_memory();
        connection
            .execute(
                "INSERT INTO active_session (id, snapshot_json, saved_at)
                 VALUES (1, '{\"version\":1,\"name\":', '2026-11-10T08:00:00Z')",
                [],
            )
            .unwrap();

        assert_eq!(load(&connection).unwrap(), None);

        let rows: i64 = connection
            .query_row("SELECT count(*) FROM active_session", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0, "the corrupt row was deleted");
    }

    #[test]
    fn empty_table_loads_none() {
        assert_eq!(load(&open_in_memory()).unwrap(), None);
    }
}
