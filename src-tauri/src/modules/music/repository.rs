//! Music settings stored as text in the key/value `preferences` table.

use rusqlite::Connection;

use super::domain::MusicSettings;
use crate::modules::preferences::repository::{read, write};
use crate::shared::error::AppError;

const FOLDER_KEY: &str = "music_folder";
const VOLUME_KEY: &str = "music_volume";
const ENABLED_KEY: &str = "music_enabled";

/// Reads the music settings. Missing values use the defaults; an unreadable
/// stored value is logged and replaced by its default.
pub fn load(connection: &Connection) -> Result<MusicSettings, AppError> {
    let defaults = MusicSettings::default();
    let folder = read(connection, FOLDER_KEY)?.filter(|folder| !folder.is_empty());
    let volume = match read(connection, VOLUME_KEY)? {
        None => defaults.volume,
        Some(text) => match text.parse::<u8>() {
            Ok(volume) if volume <= 100 => volume,
            _ => {
                log::error!("unknown stored music_volume {text:?}; using the default");
                defaults.volume
            }
        },
    };
    let enabled = match read(connection, ENABLED_KEY)?.as_deref() {
        None => defaults.enabled,
        Some("true") => true,
        Some("false") => false,
        Some(other) => {
            log::error!("unknown stored music_enabled {other:?}; using the default");
            defaults.enabled
        }
    };
    Ok(MusicSettings {
        folder,
        volume,
        enabled,
    })
}

pub fn save_folder(connection: &Connection, folder: &str) -> Result<(), AppError> {
    write(connection, FOLDER_KEY, folder)
}

pub fn save_volume(connection: &Connection, volume: u8) -> Result<(), AppError> {
    write(connection, VOLUME_KEY, &volume.min(100).to_string())
}

pub fn save_enabled(connection: &Connection, enabled: bool) -> Result<(), AppError> {
    write(
        connection,
        ENABLED_KEY,
        if enabled { "true" } else { "false" },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_in_memory;
    use crate::modules::preferences::repository as preferences;

    #[test]
    fn empty_table_loads_defaults() {
        assert_eq!(load(&open_in_memory()).unwrap(), MusicSettings::default());
    }

    #[test]
    fn settings_round_trip() {
        let connection = open_in_memory();
        save_folder(&connection, "/home/me/Music/Focus").unwrap();
        save_volume(&connection, 35).unwrap();
        save_enabled(&connection, false).unwrap();

        assert_eq!(
            load(&connection).unwrap(),
            MusicSettings {
                folder: Some("/home/me/Music/Focus".into()),
                volume: 35,
                enabled: false,
            }
        );
    }

    #[test]
    fn volume_is_clamped_when_saved() {
        let connection = open_in_memory();
        save_volume(&connection, 250).unwrap();
        assert_eq!(load(&connection).unwrap().volume, 100);
    }

    #[test]
    fn unreadable_values_fall_back_to_defaults() {
        let connection = open_in_memory();
        write(&connection, VOLUME_KEY, "loud").unwrap();
        write(&connection, ENABLED_KEY, "maybe").unwrap();

        let settings = load(&connection).unwrap();
        assert_eq!(settings.volume, MusicSettings::default().volume);
        assert_eq!(settings.enabled, MusicSettings::default().enabled);
    }

    #[test]
    fn music_settings_keep_other_preferences() {
        let connection = open_in_memory();
        preferences::save_zen_mode(&connection, true).unwrap();
        save_volume(&connection, 10).unwrap();
        assert!(preferences::load(&connection).unwrap().zen_mode);
    }
}
