//! SQLite storage: opening the database and applying ordered migrations.
//! The applied schema version is tracked in `PRAGMA user_version`.

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::shared::error::AppError;

/// Ordered migrations. Index `i` brings the schema to version `i + 1`.
/// Never edit an applied migration; append a new one instead.
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_initial.sql"),
    include_str!("migrations/0002_suggested_presets.sql"),
    include_str!("migrations/0003_active_session.sql"),
];

/// The application's database, shared through Tauri managed state.
pub struct Database(Mutex<Connection>);

impl Database {
    /// Opens (creating if needed) the database file at `path` and migrates it.
    pub fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(AppError::internal)?;
        }
        let mut connection = Connection::open(path).map_err(AppError::internal)?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(AppError::internal)?;
        prepare(&mut connection, MIGRATIONS)?;
        Ok(Self(Mutex::new(connection)))
    }

    pub fn connection(&self) -> Result<MutexGuard<'_, Connection>, AppError> {
        self.0.lock().map_err(AppError::internal)
    }
}

/// Opens a migrated in-memory database for tests.
#[cfg(test)]
pub fn open_in_memory() -> Connection {
    let mut connection = Connection::open_in_memory().unwrap();
    prepare(&mut connection, MIGRATIONS).unwrap();
    connection
}

fn prepare(connection: &mut Connection, migrations: &[&str]) -> Result<(), AppError> {
    connection
        .pragma_update(None, "foreign_keys", true)
        .map_err(AppError::internal)?;
    migrate(connection, migrations)
}

/// Applies every migration newer than the stored version. Each migration runs
/// in its own transaction together with its version bump, so a failure leaves
/// the database at the last fully applied version.
fn migrate(connection: &mut Connection, migrations: &[&str]) -> Result<(), AppError> {
    let current = schema_version(connection)?;
    if current > migrations.len() {
        return Err(AppError::internal(format!(
            "database schema version {current} is newer than this build supports ({})",
            migrations.len()
        )));
    }

    for (index, sql) in migrations.iter().enumerate().skip(current) {
        let version = index + 1;
        let transaction = connection.transaction().map_err(AppError::internal)?;
        transaction
            .execute_batch(sql)
            .map_err(|error| AppError::internal(format!("migration {version} failed: {error}")))?;
        transaction
            .pragma_update(None, "user_version", version)
            .map_err(AppError::internal)?;
        transaction.commit().map_err(AppError::internal)?;
    }
    Ok(())
}

fn schema_version(connection: &Connection) -> Result<usize, AppError> {
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(AppError::internal)?;
    usize::try_from(version).map_err(AppError::internal)
}

#[cfg(test)]
mod tests {
    use rusqlite::params;

    use super::*;

    fn tables(connection: &Connection) -> Vec<String> {
        let mut statement = connection
            .prepare(
                "SELECT name FROM sqlite_master \
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )
            .unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn insert_config(connection: &Connection, focus: i64, brk: i64) -> rusqlite::Result<usize> {
        connection.execute(
            "INSERT INTO time_block_configs (name, focus_seconds, break_seconds, source, created_at)
             VALUES ('Math Study', ?1, ?2, 'user', '2026-11-10T00:00:00Z')",
            params![focus, brk],
        )
    }

    fn insert_session(connection: &Connection) -> i64 {
        connection
            .execute(
                "INSERT INTO study_sessions
                 (name_snapshot, focus_seconds_snapshot, break_seconds_snapshot, started_at, status)
                 VALUES ('Math Study', 3000, 600, '2026-11-10T00:00:00Z', 'completed')",
                [],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    // P06-T01

    #[test]
    fn fresh_db_applies_all_migrations() {
        let mut connection = Connection::open_in_memory().unwrap();
        assert_eq!(schema_version(&connection).unwrap(), 0);

        prepare(&mut connection, MIGRATIONS).unwrap();

        assert_eq!(schema_version(&connection).unwrap(), MIGRATIONS.len());
        assert!(!tables(&connection).is_empty());
    }

    #[test]
    fn reopen_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("kryzag-db-test-{}", std::process::id()));
        let path = dir.join("nested").join("kryzag.db");
        let _ = fs::remove_dir_all(&dir);

        {
            let database = Database::open(&path).unwrap();
            let connection = database.connection().unwrap();
            insert_config(&connection, 3000, 600).unwrap();
        }
        // Reopening must not re-run migrations (which would fail on CREATE TABLE)
        // or lose data.
        let database = Database::open(&path).unwrap();
        let connection = database.connection().unwrap();
        let count = |source: &str| -> i64 {
            connection
                .query_row(
                    "SELECT count(*) FROM time_block_configs WHERE source = ?1",
                    [source],
                    |row| row.get(0),
                )
                .unwrap()
        };

        assert_eq!(count("user"), 1);
        assert_eq!(count("suggested"), 1, "seed migration not re-applied");
        assert_eq!(schema_version(&connection).unwrap(), MIGRATIONS.len());
        drop(connection);
        drop(database);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn failed_migration_rolls_back() {
        let mut connection = Connection::open_in_memory().unwrap();
        let migrations = [
            "CREATE TABLE first (a INTEGER);",
            "CREATE TABLE half_done (a INTEGER); THIS IS NOT SQL;",
        ];

        let result = prepare(&mut connection, &migrations);

        assert_eq!(result.unwrap_err().code(), "internal");
        assert_eq!(schema_version(&connection).unwrap(), 1);
        assert_eq!(tables(&connection), vec!["first"]);
    }

    #[test]
    fn newer_schema_version_is_rejected() {
        let mut connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "user_version", MIGRATIONS.len() + 1)
            .unwrap();

        assert!(prepare(&mut connection, MIGRATIONS).is_err());
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let connection = open_in_memory();

        let orphan = connection.execute(
            "INSERT INTO session_notes (session_id, notes_json) VALUES (999, '[]')",
            [],
        );

        assert!(orphan.is_err());
    }

    // P06-T02

    #[test]
    fn schema_has_expected_tables() {
        let connection = open_in_memory();

        assert_eq!(
            tables(&connection),
            vec![
                "active_session",
                "preferences",
                "session_intervals",
                "session_notes",
                "study_sessions",
                "time_block_configs",
            ]
        );
    }

    #[test]
    fn notes_json_accepts_large_document() {
        let connection = open_in_memory();
        let session_id = insert_session(&connection);
        let long_text = "x".repeat(1_000_000);
        let notes = serde_json::json!([{ "text": long_text, "kind": "bullet" }]).to_string();

        connection
            .execute(
                "INSERT INTO session_notes (session_id, notes_json) VALUES (?1, ?2)",
                params![session_id, notes],
            )
            .unwrap();
        let stored: String = connection
            .query_row(
                "SELECT notes_json FROM session_notes WHERE session_id = ?1",
                [session_id],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(stored, notes);
        assert!(stored.len() > 1_000_000);
    }

    #[test]
    fn config_check_rejects_focus_not_greater_than_break() {
        let connection = open_in_memory();

        assert!(insert_config(&connection, 3000, 600).is_ok());
        assert!(insert_config(&connection, 600, 600).is_err());
        assert!(insert_config(&connection, 300, 600).is_err());
        assert!(insert_config(&connection, 3000, 0).is_err());
    }

    #[test]
    fn session_snapshots_are_not_constrained_by_config_rules() {
        let connection = open_in_memory();

        // The focus > break rule is enforced on configurations only; sessions keep
        // whatever snapshot they recorded.
        let inserted = connection.execute(
            "INSERT INTO study_sessions
             (name_snapshot, focus_seconds_snapshot, break_seconds_snapshot, started_at, status)
             VALUES ('Legacy', 600, 600, '2026-11-10T00:00:00Z', 'ended')",
            [],
        );

        assert!(inserted.is_ok());
    }
}
