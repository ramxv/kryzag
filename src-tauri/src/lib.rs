mod infrastructure;
mod modules;
mod shared;

use infrastructure::database::Database;
use modules::history::commands as history;
use modules::music::commands as music;
use modules::preferences::commands as preferences;
use modules::presets::commands as presets;
use modules::sessions::commands as sessions;
use modules::timer::commands as timer;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(timer::new_shared_timer())
        .setup(|app| {
            let db_path = app.path().app_data_dir()?.join("kryos.db");
            let database = Database::open(&db_path).inspect_err(|_| {
                log::error!("could not open the database at {}", db_path.display());
            })?;
            app.manage(database);
            app.manage(timer::new_focus_alerts(app.handle().clone()));
            timer::spawn_ticker(app.handle().clone());
            if let Err(error) = music::setup(app.handle()) {
                log::error!("music is unavailable: {error}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                timer::persist_active_session(window.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            timer::timer_get_state,
            timer::timer_start,
            timer::timer_start_preset,
            timer::timer_pause,
            timer::timer_resume,
            timer::timer_reset,
            timer::timer_skip_break,
            timer::timer_continue,
            timer::timer_end,
            timer::active_session_pending,
            timer::active_session_resume,
            timer::active_session_discard,
            presets::presets_list,
            presets::presets_save,
            presets::presets_update,
            presets::presets_delete,
            sessions::session_save,
            sessions::session_discard,
            history::history_sessions,
            history::history_clear,
            preferences::preferences_get,
            preferences::preferences_set_theme,
            preferences::preferences_set_font,
            preferences::preferences_set_zen_mode,
            music::music_get,
            music::music_choose_folder,
            music::music_set_enabled,
            music::music_set_volume,
            music::music_next,
            music::music_select,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
