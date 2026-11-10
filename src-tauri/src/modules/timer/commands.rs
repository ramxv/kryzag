//! Tauri entry points for the timer. Each command locks the service, delegates,
//! and returns the resulting snapshot. The ticker thread publishes state events.

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};

use super::service::{STATE_EVENT, SystemClock, TimerService, TimerSnapshot, TimerUpdate};
use crate::shared::error::AppError;

pub type SharedTimer = Mutex<TimerService<SystemClock>>;

/// How often the ticker checks deadlines.
const TICK_INTERVAL: Duration = Duration::from_millis(250);

pub fn new_shared_timer() -> SharedTimer {
    Mutex::new(TimerService::new(SystemClock))
}

/// Starts the background thread that advances the timer and publishes
/// `timer://state` events. The lock is released before emitting.
pub fn spawn_ticker(app: AppHandle) {
    thread::spawn(move || {
        loop {
            thread::sleep(TICK_INTERVAL);
            let shared = app.state::<SharedTimer>();
            let update = match shared.lock() {
                Ok(mut service) => service.tick(),
                Err(error) => {
                    log::error!("timer ticker stopped: {error}");
                    return;
                }
            };
            if let Some(update) = update {
                if let Err(error) = app.emit(STATE_EVENT, &update.snapshot) {
                    log::error!("failed to emit {STATE_EVENT}: {error}");
                }
            }
        }
    });
}

fn with_service(
    shared: &SharedTimer,
    action: impl FnOnce(&mut TimerService<SystemClock>) -> Result<TimerUpdate, AppError>,
) -> Result<TimerSnapshot, AppError> {
    let mut service = shared.lock().map_err(AppError::internal)?;
    action(&mut service).map(|update| update.snapshot)
}

#[tauri::command]
pub fn timer_get_state(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, |service| Ok(service.state()))
}

#[tauri::command]
pub fn timer_start(
    shared: State<'_, SharedTimer>,
    name: String,
    focus_seconds: u32,
    break_seconds: u32,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, |service| {
        service.start(&name, focus_seconds, break_seconds)
    })
}

#[tauri::command]
pub fn timer_pause(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, TimerService::pause)
}

#[tauri::command]
pub fn timer_resume(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, TimerService::resume)
}

#[tauri::command]
pub fn timer_reset(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, TimerService::reset)
}

#[tauri::command]
pub fn timer_skip_break(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, TimerService::skip_break)
}

#[tauri::command]
pub fn timer_continue(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, TimerService::continue_session)
}

#[tauri::command]
pub fn timer_end(shared: State<'_, SharedTimer>) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, TimerService::end_session)
}
