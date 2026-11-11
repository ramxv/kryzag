//! Tauri entry points for presets.

use tauri::State;

use super::service::{self, PresetView};
use crate::infrastructure::database::Database;
use crate::shared::error::AppError;
use crate::shared::time;

#[tauri::command]
pub fn presets_list(database: State<'_, Database>) -> Result<Vec<PresetView>, AppError> {
    service::list(&*database.connection()?)
}

#[tauri::command]
pub fn presets_save(
    database: State<'_, Database>,
    name: String,
    focus_seconds: u32,
    break_seconds: u32,
) -> Result<PresetView, AppError> {
    service::save(
        &*database.connection()?,
        &name,
        focus_seconds,
        break_seconds,
        &time::now_utc(),
    )
}

#[tauri::command]
pub fn presets_update(
    database: State<'_, Database>,
    id: i64,
    name: String,
    focus_seconds: u32,
    break_seconds: u32,
) -> Result<PresetView, AppError> {
    service::update(
        &*database.connection()?,
        id,
        &name,
        focus_seconds,
        break_seconds,
    )
}

#[tauri::command]
pub fn presets_delete(database: State<'_, Database>, id: i64) -> Result<(), AppError> {
    service::delete(&*database.connection()?, id)
}
