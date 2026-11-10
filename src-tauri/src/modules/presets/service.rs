//! Preset use cases: list configurations and save new ones.

use rusqlite::Connection;
use serde::Serialize;

use super::domain::{ConfigSource, TimeBlockConfig};
use super::repository::{self, StoredPreset};
use crate::shared::error::AppError;

/// Serializable preset for the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetView {
    pub id: i64,
    pub name: String,
    pub focus_seconds: u32,
    pub break_seconds: u32,
    pub source: ConfigSource,
}

impl From<StoredPreset> for PresetView {
    fn from(preset: StoredPreset) -> Self {
        Self {
            id: preset.id,
            name: preset.config.name().to_owned(),
            focus_seconds: preset.config.focus_seconds(),
            break_seconds: preset.config.break_seconds(),
            source: preset.config.source(),
        }
    }
}

pub fn list(connection: &Connection) -> Result<Vec<PresetView>, AppError> {
    Ok(repository::list(connection)?
        .into_iter()
        .map(PresetView::from)
        .collect())
}

/// Validates and stores a user configuration. Nothing is written when the
/// configuration is invalid or duplicates an existing preset (same name and
/// durations), whether suggested or user-saved.
pub fn save(
    connection: &Connection,
    name: &str,
    focus_seconds: u32,
    break_seconds: u32,
    created_at: &str,
) -> Result<PresetView, AppError> {
    let config = TimeBlockConfig::new(name, focus_seconds, break_seconds, ConfigSource::User)?;
    let duplicate = repository::list(connection)?
        .iter()
        .any(|existing| same_values(&existing.config, &config));
    if duplicate {
        return Err(AppError::validation(
            "preset.duplicate",
            "This time block is already a preset.",
        ));
    }
    repository::insert(connection, &config, created_at).map(PresetView::from)
}

fn same_values(a: &TimeBlockConfig, b: &TimeBlockConfig) -> bool {
    a.name() == b.name()
        && a.focus_seconds() == b.focus_seconds()
        && a.break_seconds() == b.break_seconds()
}

/// Loads a stored configuration to start a session from it.
pub fn load(connection: &Connection, id: i64) -> Result<TimeBlockConfig, AppError> {
    repository::get(connection, id).map(|preset| preset.config)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::infrastructure::database::open_in_memory;
    use crate::modules::timer::service::TimerService;
    use crate::modules::timer::service::testing::FakeClock;

    const NOW: &str = "2026-11-10T08:00:00Z";

    fn user_presets(connection: &Connection) -> Vec<PresetView> {
        list(connection)
            .unwrap()
            .into_iter()
            .filter(|preset| preset.source == ConfigSource::User)
            .collect()
    }

    #[test]
    fn save_stores_user_preset() {
        let connection = open_in_memory();

        let saved = save(&connection, "  Math Study ", 3000, 600, NOW).unwrap();

        assert_eq!(saved.name, "Math Study");
        assert_eq!(saved.source, ConfigSource::User);
        assert_eq!(user_presets(&connection), vec![saved.clone()]);
        assert_eq!(
            list(&connection).unwrap().first(),
            Some(&saved),
            "newest first"
        );
    }

    #[test]
    fn save_rejects_invalid_config_without_insert() {
        let connection = open_in_memory();
        let before = list(&connection).unwrap();

        for (name, focus, brk, code) in [
            ("Even", 600, 600, "config.focus_not_greater_than_break"),
            ("Backwards", 300, 600, "config.focus_not_greater_than_break"),
            (" ", 3000, 600, "config.blank_name"),
            ("No break", 3000, 0, "config.zero_break"),
        ] {
            let error = save(&connection, name, focus, brk, NOW).unwrap_err();
            assert_eq!(error.code(), code);
        }

        assert_eq!(list(&connection).unwrap(), before);
        assert!(user_presets(&connection).is_empty());
    }

    #[test]
    fn save_rejects_duplicate_of_suggested_preset() {
        let connection = open_in_memory();
        let before = list(&connection).unwrap();

        let error = save(&connection, "Classic", 1500, 300, NOW).unwrap_err();

        assert_eq!(error.code(), "preset.duplicate");
        assert_eq!(list(&connection).unwrap(), before);
    }

    #[test]
    fn save_rejects_duplicate_of_saved_preset() {
        let connection = open_in_memory();
        save(&connection, "Math", 20, 10, NOW).unwrap();

        // Surrounding whitespace is trimmed before comparing.
        let error = save(&connection, " Math ", 20, 10, NOW).unwrap_err();

        assert_eq!(error.code(), "preset.duplicate");
        assert_eq!(user_presets(&connection).len(), 1);
    }

    #[test]
    fn save_allows_presets_that_differ_in_name_or_durations() {
        let connection = open_in_memory();

        save(&connection, "Pomodoro", 1500, 300, NOW).unwrap();
        save(&connection, "Classic", 1500, 240, NOW).unwrap();

        assert_eq!(user_presets(&connection).len(), 2);
    }

    #[test]
    fn start_unsaved_config_does_not_persist() {
        let connection = open_in_memory();
        let before = list(&connection).unwrap();
        let mut timer = TimerService::new(FakeClock::new());

        // "Do not save": the timer starts from form values alone.
        timer.start("Scratch", 1500, 300).unwrap();

        assert_eq!(list(&connection).unwrap(), before);
        assert!(user_presets(&connection).is_empty());
    }

    #[test]
    fn start_from_saved_preset_uses_its_durations() {
        let connection = open_in_memory();
        let saved = save(&connection, "Math Study", 3000, 600, NOW).unwrap();
        let mut timer = TimerService::new(FakeClock::new());

        let update = timer
            .start_config(load(&connection, saved.id).unwrap())
            .unwrap();

        let config = update.snapshot.config.unwrap();
        assert_eq!(
            (
                config.name.as_str(),
                config.focus_seconds,
                config.break_seconds
            ),
            ("Math Study", 3000, 600)
        );
        assert_eq!(update.snapshot.remaining_ms, Some(3_000_000));
    }

    #[test]
    fn load_missing_preset_is_not_found() {
        assert_eq!(
            load(&open_in_memory(), 7).unwrap_err().code(),
            "preset.not_found"
        );
    }

    #[test]
    fn preset_view_serializes_camel_case() {
        let connection = open_in_memory();
        let saved = save(&connection, "Math Study", 3000, 600, NOW).unwrap();

        let id = saved.id;
        assert_eq!(
            serde_json::to_value(saved).unwrap(),
            json!({
                "id": id,
                "name": "Math Study",
                "focusSeconds": 3000,
                "breakSeconds": 600,
                "source": "user"
            })
        );
    }
}
