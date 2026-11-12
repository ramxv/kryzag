//! Persistence for saved study sessions (`study_sessions`, `session_intervals`).

#[cfg(test)]
use rusqlite::OptionalExtension;
use rusqlite::{Connection, params};

use crate::modules::timer::domain::{IntervalKind, IntervalOutcome};
use crate::modules::timer::service::SessionRecord;
use crate::shared::error::AppError;

/// Saves a session and its intervals in one transaction; returns its id.
pub fn save(connection: &mut Connection, record: &SessionRecord) -> Result<i64, AppError> {
    let transaction = connection.transaction().map_err(AppError::internal)?;
    transaction
        .execute(
            "INSERT INTO study_sessions
             (config_id, name_snapshot, focus_seconds_snapshot, break_seconds_snapshot,
              started_at, ended_at, status)
             -- The preset may have been deleted during the session; then keep no link.
             VALUES ((SELECT id FROM time_block_configs WHERE id = ?1), ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                record.preset_id,
                record.name,
                record.focus_seconds,
                record.break_seconds,
                record.started_at,
                record.ended_at,
                if record.completed {
                    "completed"
                } else {
                    "incomplete"
                },
            ],
        )
        .map_err(AppError::internal)?;
    let session_id = transaction.last_insert_rowid();

    for interval in &record.intervals {
        transaction
            .execute(
                "INSERT INTO session_intervals
                 (session_id, kind, started_at, ended_at, elapsed_seconds, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    session_id,
                    kind_text(interval.kind),
                    interval.started_at,
                    interval.ended_at,
                    i64::try_from(interval.elapsed_seconds).map_err(AppError::internal)?,
                    outcome_text(interval.outcome),
                ],
            )
            .map_err(AppError::internal)?;
    }

    transaction.commit().map_err(AppError::internal)?;
    Ok(session_id)
}

/// A saved session as stored. Only tests read sessions back for now.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSession {
    pub id: i64,
    pub config_id: Option<i64>,
    pub name: String,
    pub focus_seconds: u32,
    pub break_seconds: u32,
    pub started_at: String,
    pub ended_at: String,
    pub status: String,
    /// `(kind, started_at, ended_at, elapsed_seconds, status)`, in order.
    pub intervals: Vec<(String, String, String, i64, String)>,
}

#[cfg(test)]
pub fn get(connection: &Connection, id: i64) -> Result<StoredSession, AppError> {
    let session = connection
        .query_row(
            "SELECT id, config_id, name_snapshot, focus_seconds_snapshot, break_seconds_snapshot,
                    started_at, ended_at, status
             FROM study_sessions WHERE id = ?1",
            [id],
            |row| {
                Ok(StoredSession {
                    id: row.get(0)?,
                    config_id: row.get(1)?,
                    name: row.get(2)?,
                    focus_seconds: row.get(3)?,
                    break_seconds: row.get(4)?,
                    started_at: row.get(5)?,
                    ended_at: row.get(6)?,
                    status: row.get(7)?,
                    intervals: Vec::new(),
                })
            },
        )
        .optional()
        .map_err(AppError::internal)?;
    let mut session = session.ok_or_else(|| {
        AppError::not_found("session.not_found", "That session no longer exists.")
    })?;

    let mut statement = connection
        .prepare(
            "SELECT kind, started_at, ended_at, elapsed_seconds, status
             FROM session_intervals WHERE session_id = ?1 ORDER BY id",
        )
        .map_err(AppError::internal)?;
    session.intervals = statement
        .query_map([id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .map_err(AppError::internal)?
        .collect::<Result<_, _>>()
        .map_err(AppError::internal)?;
    Ok(session)
}

fn kind_text(kind: IntervalKind) -> &'static str {
    match kind {
        IntervalKind::Focus => "focus",
        IntervalKind::Break => "break",
    }
}

fn outcome_text(outcome: IntervalOutcome) -> &'static str {
    match outcome {
        IntervalOutcome::Completed => "completed",
        IntervalOutcome::Skipped => "skipped",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_in_memory;
    use crate::modules::timer::service::IntervalRow;

    fn record(preset_id: Option<i64>) -> SessionRecord {
        SessionRecord {
            preset_id,
            name: "Math Study".to_owned(),
            focus_seconds: 20,
            break_seconds: 10,
            started_at: "2026-11-10T08:00:00Z".to_owned(),
            ended_at: "2026-11-10T08:00:45Z".to_owned(),
            completed: true,
            intervals: vec![
                IntervalRow {
                    kind: IntervalKind::Focus,
                    started_at: "2026-11-10T08:00:00Z".to_owned(),
                    ended_at: "2026-11-10T08:00:20Z".to_owned(),
                    elapsed_seconds: 20,
                    outcome: IntervalOutcome::Completed,
                },
                IntervalRow {
                    kind: IntervalKind::Break,
                    started_at: "2026-11-10T08:00:30Z".to_owned(),
                    ended_at: "2026-11-10T08:00:34Z".to_owned(),
                    elapsed_seconds: 4,
                    outcome: IntervalOutcome::Skipped,
                },
            ],
        }
    }

    fn count(connection: &Connection, table: &str) -> i64 {
        connection
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    #[test]
    fn save_session_round_trip() {
        let mut connection = open_in_memory();

        let id = save(&mut connection, &record(None)).unwrap();
        let stored = get(&connection, id).unwrap();

        assert_eq!(
            stored,
            StoredSession {
                id,
                config_id: None,
                name: "Math Study".to_owned(),
                focus_seconds: 20,
                break_seconds: 10,
                started_at: "2026-11-10T08:00:00Z".to_owned(),
                ended_at: "2026-11-10T08:00:45Z".to_owned(),
                status: "completed".to_owned(),
                intervals: vec![
                    (
                        "focus".to_owned(),
                        "2026-11-10T08:00:00Z".to_owned(),
                        "2026-11-10T08:00:20Z".to_owned(),
                        20,
                        "completed".to_owned(),
                    ),
                    (
                        "break".to_owned(),
                        "2026-11-10T08:00:30Z".to_owned(),
                        "2026-11-10T08:00:34Z".to_owned(),
                        4,
                        "skipped".to_owned(),
                    ),
                ],
            }
        );
    }

    #[test]
    fn incomplete_session_saved_with_incomplete_status() {
        let mut connection = open_in_memory();
        let mut incomplete = record(None);
        incomplete.completed = false;

        let id = save(&mut connection, &incomplete).unwrap();

        assert_eq!(get(&connection, id).unwrap().status, "incomplete");
    }

    #[test]
    fn snapshot_unchanged_after_preset_edit() {
        let mut connection = open_in_memory();
        connection
            .execute(
                "INSERT INTO time_block_configs (name, focus_seconds, break_seconds, source, created_at)
                 VALUES ('Math Study', 20, 10, 'user', '2026-11-10T07:00:00Z')",
                [],
            )
            .unwrap();
        let preset_id = connection.last_insert_rowid();
        let id = save(&mut connection, &record(Some(preset_id))).unwrap();

        connection
            .execute(
                "UPDATE time_block_configs SET name = 'Physics', focus_seconds = 3000,
                 break_seconds = 600 WHERE id = ?1",
                [preset_id],
            )
            .unwrap();
        let stored = get(&connection, id).unwrap();

        assert_eq!(stored.config_id, Some(preset_id));
        assert_eq!(
            (
                stored.name.as_str(),
                stored.focus_seconds,
                stored.break_seconds
            ),
            ("Math Study", 20, 10)
        );
    }

    #[test]
    fn deleting_the_preset_keeps_the_session() {
        let mut connection = open_in_memory();
        // The seeded Classic Pomodoro preset has id 1.
        let id = save(&mut connection, &record(Some(1))).unwrap();

        connection
            .execute("DELETE FROM time_block_configs WHERE id = 1", [])
            .unwrap();
        let stored = get(&connection, id).unwrap();

        assert_eq!(stored.config_id, None);
        assert_eq!(stored.name, "Math Study");
    }

    #[test]
    fn session_saved_after_its_preset_was_deleted() {
        let mut connection = open_in_memory();
        connection
            .execute("DELETE FROM time_block_configs WHERE id = 1", [])
            .unwrap();

        // The session started from preset 1 before it was deleted.
        let id = save(&mut connection, &record(Some(1))).unwrap();

        let stored = get(&connection, id).unwrap();
        assert_eq!(stored.config_id, None);
        assert_eq!(stored.name, "Math Study");
    }

    #[test]
    fn save_is_atomic_on_failure() {
        let mut connection = open_in_memory();
        // Make the second interval insert fail after the session row and the
        // first interval have been written inside the transaction.
        connection
            .execute_batch(
                "CREATE TRIGGER fail_on_break BEFORE INSERT ON session_intervals
                 WHEN NEW.kind = 'break'
                 BEGIN SELECT RAISE(ABORT, 'simulated failure'); END;",
            )
            .unwrap();

        let error = save(&mut connection, &record(None)).unwrap_err();

        assert_eq!(error.code(), "internal");
        assert_eq!(count(&connection, "study_sessions"), 0);
        assert_eq!(count(&connection, "session_intervals"), 0);
    }

    #[test]
    fn get_missing_session_is_not_found() {
        assert_eq!(
            get(&open_in_memory(), 5).unwrap_err().code(),
            "session.not_found"
        );
    }
}
