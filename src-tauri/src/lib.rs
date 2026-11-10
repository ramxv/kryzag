mod infrastructure;
mod modules;
mod shared;

use modules::timer::commands as timer;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(timer::new_shared_timer())
        .setup(|app| {
            app.manage(timer::new_focus_alerts(app.handle().clone()));
            timer::spawn_ticker(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            timer::timer_get_state,
            timer::timer_start,
            timer::timer_pause,
            timer::timer_resume,
            timer::timer_reset,
            timer::timer_skip_break,
            timer::timer_continue,
            timer::timer_end,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
