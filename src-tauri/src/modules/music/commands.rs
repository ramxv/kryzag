//! Tauri entry points for focus music, plus its startup and timer follower.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use super::domain::plays_during;
use super::repository;
use super::service::{Music, MusicView};
use crate::infrastructure::database::Database;
use crate::infrastructure::music_player::MusicPlayer;
use crate::modules::timer::commands::SharedTimer;
use crate::shared::error::AppError;

/// Emitted with a `MusicView` when the track changes or playback starts or
/// stops.
pub const STATE_EVENT: &str = "music://state";

/// How often music checks the timer.
const FOLLOW_INTERVAL: Duration = Duration::from_millis(250);

/// Loads the settings, starts the player and the timer follower, and loads
/// the saved folder. Music problems are logged and never stop the app.
pub fn setup(app: &AppHandle) -> Result<(), AppError> {
    let settings = repository::load(&*app.state::<Database>().connection()?)?;
    let folder = settings.folder.clone();

    let handle = app.clone();
    let player = MusicPlayer::spawn(Box::new(move |track| {
        let Some(music) = handle.try_state::<Music>() else {
            return;
        };
        match music.set_track(track) {
            Ok(view) => emit(&handle, &view),
            Err(error) => log::error!("could not record the current track: {error}"),
        }
    }));
    app.manage(Music::new(settings, player));

    // Scanning reads every track's tags, so it runs off the startup path and
    // announces the result when done.
    if let Some(folder) = folder {
        let app = app.clone();
        thread::spawn(
            move || match app.state::<Music>().load_folder(Path::new(&folder)) {
                Ok(view) => emit(&app, &view),
                Err(error) => log::error!("could not load the music folder: {error}"),
            },
        );
    }
    spawn_follower(app.clone());
    Ok(())
}

fn emit(app: &AppHandle, view: &MusicView) {
    if let Err(error) = app.emit(STATE_EVENT, view) {
        log::error!("failed to emit {STATE_EVENT}: {error}");
    }
}

/// Plays music only while focus is running (`domain::plays_during`).
fn spawn_follower(app: AppHandle) {
    thread::spawn(move || {
        loop {
            thread::sleep(FOLLOW_INTERVAL);
            let focus_running = match app.state::<SharedTimer>().lock() {
                Ok(service) => plays_during(service.timer_state()),
                Err(error) => {
                    log::error!("music stopped following the timer: {error}");
                    return;
                }
            };
            if let Some(view) = app.state::<Music>().follow_timer(focus_running) {
                emit(&app, &view);
            }
        }
    });
}

#[tauri::command]
pub fn music_get(music: State<'_, Music>) -> Result<MusicView, AppError> {
    music.view()
}

/// Opens a folder picker. Cancelling keeps the current folder. Async so the
/// blocking dialog runs off the main thread.
#[tauri::command]
pub async fn music_choose_folder(
    app: AppHandle,
    database: State<'_, Database>,
    music: State<'_, Music>,
) -> Result<MusicView, AppError> {
    let Some(picked) = app.dialog().file().blocking_pick_folder() else {
        return music.view();
    };
    let folder: PathBuf = picked.into_path().map_err(AppError::internal)?;
    repository::save_folder(&*database.connection()?, &folder.to_string_lossy())?;
    music.load_folder(&folder)
}

#[tauri::command]
pub fn music_set_enabled(
    database: State<'_, Database>,
    music: State<'_, Music>,
    enabled: bool,
) -> Result<MusicView, AppError> {
    repository::save_enabled(&*database.connection()?, enabled)?;
    music.set_enabled(enabled)
}

#[tauri::command]
pub fn music_set_volume(
    database: State<'_, Database>,
    music: State<'_, Music>,
    volume: u8,
) -> Result<MusicView, AppError> {
    repository::save_volume(&*database.connection()?, volume)?;
    music.set_volume(volume)
}

/// Plays the chosen track next; also switches music back on (saved).
#[tauri::command]
pub fn music_select(
    database: State<'_, Database>,
    music: State<'_, Music>,
    index: usize,
) -> Result<MusicView, AppError> {
    let view = music.select(index)?;
    repository::save_enabled(&*database.connection()?, true)?;
    Ok(view)
}

#[tauri::command]
pub fn music_next(music: State<'_, Music>) -> Result<MusicView, AppError> {
    music.next();
    music.view()
}
