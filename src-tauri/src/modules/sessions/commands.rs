//! Tauri entry points for ending a session.

use tauri::State;

use super::service;
use crate::infrastructure::database::Database;
use crate::modules::timer::commands::SharedTimer;
use crate::modules::timer::service::TimerSnapshot;
use crate::shared::error::AppError;

#[tauri::command]
pub fn session_save(
    shared: State<'_, SharedTimer>,
    database: State<'_, Database>,
) -> Result<TimerSnapshot, AppError> {
    let mut timer = shared.lock().map_err(AppError::internal)?;
    let mut connection = database.connection()?;
    service::save_session(&mut timer, &mut connection).map(|update| update.snapshot)
}

#[tauri::command]
pub fn session_discard(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    let mut timer = shared.lock().map_err(AppError::internal)?;
    service::discard_session(&mut timer).map(|update| update.snapshot)
}
