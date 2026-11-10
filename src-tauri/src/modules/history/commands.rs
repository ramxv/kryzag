//! Tauri entry points for History.

use tauri::State;

use super::repository::{self, SessionSummary};
use crate::infrastructure::database::Database;
use crate::shared::error::AppError;

#[tauri::command]
pub fn history_sessions(database: State<'_, Database>) -> Result<Vec<SessionSummary>, AppError> {
    repository::list(&*database.connection()?)
}
