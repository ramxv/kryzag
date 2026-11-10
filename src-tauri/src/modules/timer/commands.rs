//! Tauri entry points for the timer. Each command locks the service, delegates,
//! releases the lock, fires any alerts, and returns the snapshot. The ticker
//! thread publishes state events.

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};

use super::effects::{self, FocusAlert};
use super::repository;
use super::service::{
    PendingSession, Persist, STATE_EVENT, SystemClock, TimerService, TimerSnapshot, TimerStatus,
    TimerUpdate,
};
use crate::infrastructure::database::Database;
use crate::infrastructure::{audio, notifications};
use crate::modules::presets::service as presets;
use crate::shared::error::AppError;

pub type SharedTimer = Mutex<TimerService<SystemClock>>;

/// Alerts fired when a focus interval completes.
pub struct FocusAlerts(Vec<Box<dyn FocusAlert>>);

/// How often the ticker checks deadlines.
const TICK_INTERVAL: Duration = Duration::from_millis(250);

pub fn new_shared_timer() -> SharedTimer {
    Mutex::new(TimerService::new(SystemClock))
}

pub fn new_focus_alerts(app: AppHandle) -> FocusAlerts {
    FocusAlerts(vec![Box::new(NotificationAlert(app)), Box::new(SoundAlert)])
}

/// Shows an OS notification. Failures (such as a denied permission or a
/// missing notification service) are logged and never stop the timer.
struct NotificationAlert(AppHandle);

impl FocusAlert for NotificationAlert {
    fn on_focus_completed(&self, session_name: &str) {
        let body = format!("{session_name}: your break starts in 10 seconds.");
        if let Err(error) = notifications::show(&self.0, "Focus complete", &body) {
            log::error!("focus notification failed: {error}");
        }
    }
}

/// Plays the focus-complete sound. Failures are logged by the adapter.
struct SoundAlert;

impl FocusAlert for SoundAlert {
    fn on_focus_completed(&self, _session_name: &str) {
        audio::play_focus_complete();
    }
}

fn deliver(alerts: &FocusAlerts, update: &TimerUpdate) {
    let session_name = update
        .snapshot
        .config
        .as_ref()
        .map_or("", |config| config.name.as_str());
    effects::dispatch(&update.effects, session_name, &alerts.0);
}

/// Starts the background thread that advances the timer, fires alerts, and
/// publishes `timer://state` events. The lock is released before either.
pub fn spawn_ticker(app: AppHandle) {
    thread::spawn(move || {
        loop {
            thread::sleep(TICK_INTERVAL);
            let shared = app.state::<SharedTimer>();
            let (update, persist) = match shared.lock() {
                Ok(mut service) => (service.tick(), service.persistence()),
                Err(error) => {
                    log::error!("timer ticker stopped: {error}");
                    return;
                }
            };
            if let Some(update) = update {
                deliver(&app.state::<FocusAlerts>(), &update);
                if let Err(error) = app.emit(STATE_EVENT, &update.snapshot) {
                    log::error!("failed to emit {STATE_EVENT}: {error}");
                }
            }
            if let Some(persist) = persist {
                write_active_session(&app, persist);
            }
        }
    });
}

/// Stores or clears the session in progress. Failures are logged; the timer
/// keeps running either way.
fn write_active_session(app: &AppHandle, persist: Persist) {
    let database = app.state::<Database>();
    let result = database.connection().and_then(|connection| match &persist {
        Persist::Save(session) => repository::save(&connection, session),
        Persist::Clear => repository::clear(&connection),
    });
    if let Err(error) = result {
        log::error!("could not persist the active session: {error}");
    }
}

/// Persists the current session immediately, e.g. when the window closes.
pub fn persist_active_session(app: &AppHandle) {
    let persist = match app.state::<SharedTimer>().lock() {
        Ok(mut service) => service.persist_now(),
        Err(error) => {
            log::error!("could not read the timer to persist it: {error}");
            return;
        }
    };
    write_active_session(app, persist);
}

/// The interrupted session waiting to be resumed, if any. Only offered while
/// the timer is idle (at launch).
#[tauri::command]
pub fn active_session_pending(
    shared: State<'_, SharedTimer>,
    database: State<'_, Database>,
) -> Result<Option<PendingSession>, AppError> {
    let idle = {
        let mut service = shared.lock().map_err(AppError::internal)?;
        service.state().snapshot.status == TimerStatus::Idle
    };
    if !idle {
        return Ok(None);
    }
    let stored = repository::load(&*database.connection()?)?;
    Ok(stored.as_ref().map(PendingSession::from))
}

/// "Continue last session": restores it paused with its stored remaining time.
#[tauri::command]
pub fn active_session_resume(
    shared: State<'_, SharedTimer>,
    database: State<'_, Database>,
) -> Result<TimerSnapshot, AppError> {
    let stored = repository::load(&*database.connection()?)?.ok_or_else(|| {
        AppError::not_found(
            "active_session.not_found",
            "There is no previous session to continue.",
        )
    })?;
    let mut service = shared.lock().map_err(AppError::internal)?;
    service.restore(stored).map(|update| update.snapshot)
}

/// "Start new": forgets the interrupted session.
#[tauri::command]
pub fn active_session_discard(database: State<'_, Database>) -> Result<(), AppError> {
    repository::clear(&*database.connection()?)
}

fn with_service(
    shared: &SharedTimer,
    alerts: &FocusAlerts,
    action: impl FnOnce(&mut TimerService<SystemClock>) -> Result<TimerUpdate, AppError>,
) -> Result<TimerSnapshot, AppError> {
    let update = {
        let mut service = shared.lock().map_err(AppError::internal)?;
        action(&mut service)?
    };
    deliver(alerts, &update);
    Ok(update.snapshot)
}

#[tauri::command]
pub fn timer_get_state(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, |service| Ok(service.state()))
}

#[tauri::command]
pub fn timer_start(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
    name: String,
    focus_seconds: u32,
    break_seconds: u32,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, |service| {
        service.start(&name, focus_seconds, break_seconds)
    })
}

/// Starts a session from a saved preset.
#[tauri::command]
pub fn timer_start_preset(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
    database: State<'_, Database>,
    preset_id: i64,
) -> Result<TimerSnapshot, AppError> {
    let config = presets::load(&*database.connection()?, preset_id)?;
    with_service(&shared, &alerts, |service| {
        service.start_preset(preset_id, config)
    })
}

#[tauri::command]
pub fn timer_pause(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, TimerService::pause)
}

#[tauri::command]
pub fn timer_resume(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, TimerService::resume)
}

#[tauri::command]
pub fn timer_reset(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, TimerService::reset)
}

#[tauri::command]
pub fn timer_skip_break(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, TimerService::skip_break)
}

#[tauri::command]
pub fn timer_continue(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, TimerService::continue_session)
}

#[tauri::command]
pub fn timer_end(
    shared: State<'_, SharedTimer>,
    alerts: State<'_, FocusAlerts>,
) -> Result<TimerSnapshot, AppError> {
    with_service(&shared, &alerts, TimerService::end_session)
}
