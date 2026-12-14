//! Persistence for time-block configurations (`time_block_configs`).

use rusqlite::{Connection, OptionalExtension, Row, params};

use super::domain::{ConfigSource, TimeBlockConfig};
use crate::shared::error::AppError;

/// A configuration stored in the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPreset {
    pub id: i64,
    pub config: TimeBlockConfig,
    pub created_at: String,
}

pub fn insert(
    connection: &Connection,
    config: &TimeBlockConfig,
    created_at: &str,
) -> Result<StoredPreset, AppError> {
    connection
        .execute(
            "INSERT INTO time_block_configs (name, focus_seconds, break_seconds, source, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                config.name(),
                config.focus_seconds(),
                config.break_seconds(),
                source_text(config.source()),
                created_at,
            ],
        )
        .map_err(AppError::internal)?;
    Ok(StoredPreset {
        id: connection.last_insert_rowid(),
        config: config.clone(),
        created_at: created_at.to_owned(),
    })
}

/// All configurations, newest first.
pub fn list(connection: &Connection) -> Result<Vec<StoredPreset>, AppError> {
    let mut statement = connection
        .prepare(
            "SELECT id, name, focus_seconds, break_seconds, source, created_at
             FROM time_block_configs ORDER BY created_at DESC, id DESC",
        )
        .map_err(AppError::internal)?;
    let rows = statement
        .query_map([], read_row)
        .map_err(AppError::internal)?;
    rows.map(|row| row.map_err(AppError::internal)?).collect()
}

pub fn get(connection: &Connection, id: i64) -> Result<StoredPreset, AppError> {
    connection
        .query_row(
            "SELECT id, name, focus_seconds, break_seconds, source, created_at
             FROM time_block_configs WHERE id = ?1",
            [id],
            read_row,
        )
        .optional()
        .map_err(AppError::internal)?
        .ok_or_else(not_found)?
}

/// Replaces a preset's name and durations, keeping its id, source and
/// creation time.
pub fn update(
    connection: &Connection,
    id: i64,
    config: &TimeBlockConfig,
) -> Result<StoredPreset, AppError> {
    let changed = connection
        .execute(
            "UPDATE time_block_configs SET name = ?1, focus_seconds = ?2, break_seconds = ?3
             WHERE id = ?4",
            params![
                config.name(),
                config.focus_seconds(),
                config.break_seconds(),
                id
            ],
        )
        .map_err(AppError::internal)?;
    if changed == 0 {
        return Err(not_found());
    }
    get(connection, id)
}

/// Deletes a preset. Saved sessions keep their snapshot; their link to the
/// preset is cleared by the `ON DELETE SET NULL` foreign key.
pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = connection
        .execute("DELETE FROM time_block_configs WHERE id = ?1", [id])
        .map_err(AppError::internal)?;
    if deleted == 0 {
        return Err(not_found());
    }
    Ok(())
}

fn not_found() -> AppError {
    AppError::not_found("preset.not_found", "That preset no longer exists.")
}

/// Reads a row and revalidates it through the domain constructor, so a
/// corrupt row surfaces as an internal error instead of an invalid config.
fn read_row(row: &Row<'_>) -> rusqlite::Result<Result<StoredPreset, AppError>> {
    let id: i64 = row.get(0)?;
    let name: String = row.get(1)?;
    let focus_seconds: u32 = row.get(2)?;
    let break_seconds: u32 = row.get(3)?;
    let source: String = row.get(4)?;
    let created_at: String = row.get(5)?;

    Ok(parse_source(&source)
        .and_then(|source| TimeBlockConfig::new(&name, focus_seconds, break_seconds, source))
        .map(|config| StoredPreset {
            id,
            config,
            created_at,
        })
        .map_err(|_| AppError::internal(format!("invalid time_block_configs row {id}"))))
}

fn source_text(source: ConfigSource) -> &'static str {
    match source {
        ConfigSource::Suggested => "suggested",
        ConfigSource::User => "user",
    }
}

fn parse_source(text: &str) -> Result<ConfigSource, AppError> {
    match text {
        "suggested" => Ok(ConfigSource::Suggested),
        "user" => Ok(ConfigSource::User),
        other => Err(AppError::internal(format!(
            "unknown config source {other:?}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_in_memory;

    fn config(name: &str, source: ConfigSource) -> TimeBlockConfig {
        TimeBlockConfig::new(name, 3000, 600, source).unwrap()
    }

    #[test]
    fn insert_and_get_round_trip() {
        let connection = open_in_memory();
        let saved = insert(
            &connection,
            &config("Math Study", ConfigSource::User),
            "2026-11-10T08:00:00Z",
        )
        .unwrap();

        let loaded = get(&connection, saved.id).unwrap();

        assert_eq!(loaded, saved);
        assert_eq!(loaded.config.name(), "Math Study");
        assert_eq!(loaded.config.focus_seconds(), 3000);
        assert_eq!(loaded.config.break_seconds(), 600);
        assert_eq!(loaded.config.source(), ConfigSource::User);
        assert_eq!(loaded.created_at, "2026-11-10T08:00:00Z");
    }

    #[test]
    fn list_includes_source() {
        let connection = open_in_memory();
        insert(
            &connection,
            &config("Suggested", ConfigSource::Suggested),
            "2026-11-10T08:00:00Z",
        )
        .unwrap();
        insert(
            &connection,
            &config("Mine", ConfigSource::User),
            "2026-11-10T09:00:00Z",
        )
        .unwrap();

        let listed: Vec<(String, ConfigSource)> = list(&connection)
            .unwrap()
            .into_iter()
            .map(|preset| (preset.config.name().to_owned(), preset.config.source()))
            .collect();

        assert_eq!(
            listed,
            vec![
                ("Mine".to_owned(), ConfigSource::User),
                ("Suggested".to_owned(), ConfigSource::Suggested),
                // Seeded by migration 0002 with an older created_at.
                ("Classic Pomodoro".to_owned(), ConfigSource::Suggested),
            ]
        );
    }

    #[test]
    fn fresh_database_lists_only_the_classic_suggestion() {
        let presets = list(&open_in_memory()).unwrap();

        let classic: Vec<_> = presets
            .iter()
            .map(|preset| {
                (
                    preset.config.name(),
                    preset.config.focus_seconds(),
                    preset.config.break_seconds(),
                    preset.config.source(),
                )
            })
            .collect();
        assert_eq!(
            classic,
            vec![("Classic Pomodoro", 1500, 300, ConfigSource::Suggested)]
        );
    }

    #[test]
    fn suggested_seed_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("kryzag-seed-test-{}", std::process::id()));
        let path = dir.join("kryzag.db");
        let _ = std::fs::remove_dir_all(&dir);

        for _ in 0..3 {
            let database = crate::infrastructure::database::Database::open(&path).unwrap();
            drop(database);
        }
        let database = crate::infrastructure::database::Database::open(&path).unwrap();
        let suggested: Vec<String> = list(&database.connection().unwrap())
            .unwrap()
            .into_iter()
            .filter(|preset| preset.config.source() == ConfigSource::Suggested)
            .map(|preset| preset.config.name().to_owned())
            .collect();

        assert_eq!(suggested, vec!["Classic Pomodoro"]);
        drop(database);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn get_missing_returns_not_found() {
        let connection = open_in_memory();

        let error = get(&connection, 42).unwrap_err();

        assert_eq!(error.code(), "preset.not_found");
    }

    #[test]
    fn corrupt_row_is_an_internal_error() {
        let connection = open_in_memory();
        // Bypass the CHECK constraints to simulate a row written by a buggy build.
        connection
            .execute_batch(
                "PRAGMA ignore_check_constraints = ON;
                 INSERT INTO time_block_configs (name, focus_seconds, break_seconds, source, created_at)
                 VALUES ('Bad', 600, 600, 'user', '2026-11-10T08:00:00Z');",
            )
            .unwrap();

        assert_eq!(list(&connection).unwrap_err().code(), "internal");
    }
}
