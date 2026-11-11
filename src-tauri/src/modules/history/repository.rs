//! Read-only view of saved study sessions for the History screen.

use rusqlite::Connection;
use serde::Serialize;

use crate::shared::error::AppError;

/// One saved session as listed in History.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub id: i64,
    pub name: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub focus_seconds: u32,
    pub break_seconds: u32,
    /// Breaks that finished or were skipped, i.e. completed focus/break cycles.
    pub completed_cycles: u32,
    /// Measured focus time across the session's focus intervals.
    pub focus_time_seconds: u64,
    pub completed: bool,
}

/// Every saved session, newest first.
pub fn list(connection: &Connection) -> Result<Vec<SessionSummary>, AppError> {
    let mut statement = connection
        .prepare(
            "SELECT s.id, s.name_snapshot, s.started_at, s.ended_at,
                    s.focus_seconds_snapshot, s.break_seconds_snapshot, s.status,
                    (SELECT count(*) FROM session_intervals i
                      WHERE i.session_id = s.id AND i.kind = 'break'),
                    (SELECT coalesce(sum(i.elapsed_seconds), 0) FROM session_intervals i
                      WHERE i.session_id = s.id AND i.kind = 'focus')
             FROM study_sessions s
             ORDER BY s.started_at DESC, s.id DESC",
        )
        .map_err(AppError::internal)?;
    let rows = statement
        .query_map([], |row| {
            let status: String = row.get(6)?;
            Ok(SessionSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                started_at: row.get(2)?,
                ended_at: row.get(3)?,
                focus_seconds: row.get(4)?,
                break_seconds: row.get(5)?,
                completed: status == "completed",
                completed_cycles: row.get(7)?,
                focus_time_seconds: row.get(8)?,
            })
        })
        .map_err(AppError::internal)?;
    rows.collect::<Result<_, _>>().map_err(AppError::internal)
}

/// Deletes every saved session; their intervals go with them (`ON DELETE
/// CASCADE`). Presets and the resumable session are not touched. Returns how
/// many sessions were removed.
pub fn clear(connection: &Connection) -> Result<usize, AppError> {
    connection
        .execute("DELETE FROM study_sessions", [])
        .map_err(AppError::internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_in_memory;
    use crate::modules::sessions::repository as sessions;
    use crate::modules::timer::domain::{IntervalKind, IntervalOutcome};
    use crate::modules::timer::service::{IntervalRow, SessionRecord};

    fn interval(kind: IntervalKind, elapsed: u64, outcome: IntervalOutcome) -> IntervalRow {
        IntervalRow {
            kind,
            started_at: "2026-11-10T08:00:00Z".to_owned(),
            ended_at: "2026-11-10T08:00:00Z".to_owned(),
            elapsed_seconds: elapsed,
            outcome,
        }
    }

    fn record(
        name: &str,
        started_at: &str,
        completed: bool,
        intervals: Vec<IntervalRow>,
    ) -> SessionRecord {
        SessionRecord {
            preset_id: None,
            name: name.to_owned(),
            focus_seconds: 1500,
            break_seconds: 300,
            started_at: started_at.to_owned(),
            ended_at: started_at.to_owned(),
            completed,
            intervals,
        }
    }

    #[test]
    fn history_lists_sessions_newest_first() {
        let mut connection = open_in_memory();
        for (name, at) in [
            ("Monday", "2026-11-09T08:00:00Z"),
            ("Wednesday", "2026-11-11T08:00:00Z"),
            ("Tuesday", "2026-11-10T08:00:00Z"),
        ] {
            sessions::save(&mut connection, &record(name, at, true, vec![])).unwrap();
        }

        let names: Vec<String> = list(&connection)
            .unwrap()
            .into_iter()
            .map(|summary| summary.name)
            .collect();

        assert_eq!(names, vec!["Wednesday", "Tuesday", "Monday"]);
    }

    #[test]
    fn history_summarizes_cycles_and_focus_time() {
        use IntervalKind::{Break, Focus};
        use IntervalOutcome::{Completed, Skipped};
        let mut connection = open_in_memory();
        let id = sessions::save(
            &mut connection,
            &record(
                "Math",
                "2026-11-10T08:00:00Z",
                true,
                vec![
                    interval(Focus, 1500, Completed),
                    interval(Break, 300, Completed),
                    interval(Focus, 1490, Completed),
                    interval(Break, 42, Skipped),
                    interval(Focus, 1500, Completed),
                ],
            ),
        )
        .unwrap();

        let summary = list(&connection).unwrap().remove(0);

        assert_eq!(
            summary,
            SessionSummary {
                id,
                name: "Math".to_owned(),
                started_at: "2026-11-10T08:00:00Z".to_owned(),
                ended_at: Some("2026-11-10T08:00:00Z".to_owned()),
                focus_seconds: 1500,
                break_seconds: 300,
                completed_cycles: 2,
                focus_time_seconds: 4490,
                completed: true,
            }
        );
    }

    #[test]
    fn history_includes_incomplete_sessions() {
        let mut connection = open_in_memory();
        sessions::save(
            &mut connection,
            &record(
                "Interrupted",
                "2026-11-10T08:00:00Z",
                false,
                vec![interval(
                    IntervalKind::Focus,
                    600,
                    IntervalOutcome::Completed,
                )],
            ),
        )
        .unwrap();

        let summary = list(&connection).unwrap().remove(0);

        assert!(!summary.completed);
        assert_eq!(summary.completed_cycles, 0);
        assert_eq!(summary.focus_time_seconds, 600);
    }

    fn count(connection: &Connection, table: &str) -> i64 {
        connection
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    #[test]
    fn clear_removes_all_sessions_and_intervals() {
        let mut connection = open_in_memory();
        for at in ["2026-11-09T08:00:00Z", "2026-11-10T08:00:00Z"] {
            sessions::save(
                &mut connection,
                &record(
                    "Math",
                    at,
                    true,
                    vec![
                        interval(IntervalKind::Focus, 1500, IntervalOutcome::Completed),
                        interval(IntervalKind::Break, 300, IntervalOutcome::Completed),
                    ],
                ),
            )
            .unwrap();
        }

        let removed = clear(&connection).unwrap();

        assert_eq!(removed, 2);
        assert!(list(&connection).unwrap().is_empty());
        assert_eq!(count(&connection, "session_intervals"), 0);
    }

    #[test]
    fn clear_keeps_presets_and_active_session() {
        let mut connection = open_in_memory();
        sessions::save(
            &mut connection,
            &record("Math", "2026-11-10T08:00:00Z", true, vec![]),
        )
        .unwrap();
        connection
            .execute(
                "INSERT INTO active_session (id, snapshot_json, saved_at)
                 VALUES (1, '{}', '2026-11-10T09:00:00Z')",
                [],
            )
            .unwrap();
        let presets_before = count(&connection, "time_block_configs");

        clear(&connection).unwrap();

        assert_eq!(count(&connection, "time_block_configs"), presets_before);
        assert_eq!(count(&connection, "active_session"), 1);
    }

    #[test]
    fn clear_on_empty_history_is_ok() {
        assert_eq!(clear(&open_in_memory()).unwrap(), 0);
    }

    #[test]
    fn history_empty_when_no_sessions() {
        assert!(list(&open_in_memory()).unwrap().is_empty());
    }

    #[test]
    fn summary_serializes_camel_case() {
        let mut connection = open_in_memory();
        sessions::save(
            &mut connection,
            &record("Math", "2026-11-10T08:00:00Z", true, vec![]),
        )
        .unwrap();

        let value = serde_json::to_value(list(&connection).unwrap().remove(0)).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "id": 1,
                "name": "Math",
                "startedAt": "2026-11-10T08:00:00Z",
                "endedAt": "2026-11-10T08:00:00Z",
                "focusSeconds": 1500,
                "breakSeconds": 300,
                "completedCycles": 0,
                "focusTimeSeconds": 0,
                "completed": true
            })
        );
    }
}
