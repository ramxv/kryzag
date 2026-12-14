//! Preferences stored as text in the key/value `preferences` table.

use rusqlite::{Connection, OptionalExtension, params};

use super::domain::{AccentChoice, FontChoice, Preferences, ThemeChoice};
use crate::shared::error::AppError;

const THEME_KEY: &str = "theme";
const ACCENT_KEY: &str = "igui_accent";
const ZEN_MODE_KEY: &str = "zen_mode";
const FONT_KEY: &str = "font";

/// Reads all preferences. Missing values use the defaults; an unreadable
/// stored value is logged and replaced by its default.
pub fn load(connection: &Connection) -> Result<Preferences, AppError> {
    let defaults = Preferences::default();
    let theme = match read(connection, THEME_KEY)? {
        None => defaults.theme,
        Some(text) => ThemeChoice::parse(&text).unwrap_or_else(|_| {
            log::error!("unknown stored theme {text:?}; using the default");
            defaults.theme
        }),
    };
    let accent = match read(connection, ACCENT_KEY)? {
        None => defaults.accent,
        Some(text) => AccentChoice::parse(&text).unwrap_or_else(|_| {
            log::error!("unknown stored accent {text:?}; using the default");
            defaults.accent
        }),
    };
    let font = match read(connection, FONT_KEY)? {
        None => defaults.font,
        Some(text) => FontChoice::parse(&text).unwrap_or_else(|_| {
            log::error!("unknown stored font {text:?}; using the default");
            defaults.font
        }),
    };
    let zen_mode = match read(connection, ZEN_MODE_KEY)?.as_deref() {
        None => defaults.zen_mode,
        Some("true") => true,
        Some("false") => false,
        Some(other) => {
            log::error!("unknown stored zen_mode {other:?}; using the default");
            defaults.zen_mode
        }
    };
    Ok(Preferences {
        theme,
        accent,
        font,
        zen_mode,
    })
}

pub fn save_theme(connection: &Connection, theme: ThemeChoice) -> Result<(), AppError> {
    write(connection, THEME_KEY, theme.as_str())
}

pub fn save_accent(connection: &Connection, accent: AccentChoice) -> Result<(), AppError> {
    write(connection, ACCENT_KEY, accent.as_str())
}

pub fn save_font(connection: &Connection, font: FontChoice) -> Result<(), AppError> {
    write(connection, FONT_KEY, font.as_str())
}

pub fn save_zen_mode(connection: &Connection, enabled: bool) -> Result<(), AppError> {
    write(
        connection,
        ZEN_MODE_KEY,
        if enabled { "true" } else { "false" },
    )
}

pub(crate) fn read(connection: &Connection, key: &str) -> Result<Option<String>, AppError> {
    connection
        .query_row(
            "SELECT value FROM preferences WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .optional()
        .map_err(AppError::internal)
}

pub(crate) fn write(connection: &Connection, key: &str, value: &str) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(AppError::internal)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::open_in_memory;

    #[test]
    fn empty_table_loads_defaults() {
        assert_eq!(load(&open_in_memory()).unwrap(), Preferences::default());
    }

    #[test]
    fn theme_round_trip() {
        let connection = open_in_memory();

        for theme in [
            ThemeChoice::Helios,
            ThemeChoice::Selene,
            ThemeChoice::Eos,
            ThemeChoice::Igui,
            ThemeChoice::Gruvbox,
            ThemeChoice::Kryeohs,
            ThemeChoice::System,
        ] {
            save_theme(&connection, theme).unwrap();
            assert_eq!(load(&connection).unwrap().theme, theme);
        }
    }

    #[test]
    fn accent_round_trip() {
        let connection = open_in_memory();

        for accent in AccentChoice::ALL {
            save_accent(&connection, accent).unwrap();
            assert_eq!(load(&connection).unwrap().accent, accent);
        }
    }

    #[test]
    fn font_round_trip() {
        let connection = open_in_memory();

        for font in FontChoice::ALL {
            save_font(&connection, font).unwrap();
            assert_eq!(load(&connection).unwrap().font, font);
        }
    }

    #[test]
    fn zen_mode_round_trip() {
        let connection = open_in_memory();

        save_zen_mode(&connection, true).unwrap();
        assert!(load(&connection).unwrap().zen_mode);
        save_zen_mode(&connection, false).unwrap();
        assert!(!load(&connection).unwrap().zen_mode);
    }

    #[test]
    fn unknown_stored_theme_falls_back_to_default() {
        let connection = open_in_memory();
        connection
            .execute(
                "INSERT INTO preferences (key, value) VALUES ('theme', 'neon'), ('igui_accent', 'plaid'), ('font', 'papyrus'), ('zen_mode', 'maybe')",
                [],
            )
            .unwrap();

        assert_eq!(load(&connection).unwrap(), Preferences::default());
    }

    #[test]
    fn saving_one_preference_keeps_the_other() {
        let connection = open_in_memory();
        save_zen_mode(&connection, true).unwrap();
        save_font(&connection, FontChoice::Literata).unwrap();
        save_accent(&connection, AccentChoice::Ember).unwrap();

        save_theme(&connection, ThemeChoice::Eos).unwrap();

        assert_eq!(
            load(&connection).unwrap(),
            Preferences {
                theme: ThemeChoice::Eos,
                accent: AccentChoice::Ember,
                font: FontChoice::Literata,
                zen_mode: true
            }
        );
    }
}
