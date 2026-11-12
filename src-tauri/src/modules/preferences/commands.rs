//! Tauri entry points for preferences. Each returns the full, current set.

use tauri::State;

use super::domain::{AccentChoice, FontChoice, Preferences, ThemeChoice};
use super::repository;
use crate::infrastructure::database::Database;
use crate::shared::error::AppError;

#[tauri::command]
pub fn preferences_get(database: State<'_, Database>) -> Result<Preferences, AppError> {
    repository::load(&*database.connection()?)
}

/// `theme` is validated here, so an unknown value is a validation error rather
/// than a deserialization failure.
#[tauri::command]
pub fn preferences_set_theme(
    database: State<'_, Database>,
    theme: String,
) -> Result<Preferences, AppError> {
    let theme = ThemeChoice::parse(&theme)?;
    let connection = database.connection()?;
    repository::save_theme(&connection, theme)?;
    repository::load(&connection)
}

/// `accent` (the Igui theme's accent colour) is validated here, like `theme`.
#[tauri::command]
pub fn preferences_set_accent(
    database: State<'_, Database>,
    accent: String,
) -> Result<Preferences, AppError> {
    let accent = AccentChoice::parse(&accent)?;
    let connection = database.connection()?;
    repository::save_accent(&connection, accent)?;
    repository::load(&connection)
}

/// `font` is validated here, like `theme`.
#[tauri::command]
pub fn preferences_set_font(
    database: State<'_, Database>,
    font: String,
) -> Result<Preferences, AppError> {
    let font = FontChoice::parse(&font)?;
    let connection = database.connection()?;
    repository::save_font(&connection, font)?;
    repository::load(&connection)
}

#[tauri::command]
pub fn preferences_set_zen_mode(
    database: State<'_, Database>,
    enabled: bool,
) -> Result<Preferences, AppError> {
    let connection = database.connection()?;
    repository::save_zen_mode(&connection, enabled)?;
    repository::load(&connection)
}
