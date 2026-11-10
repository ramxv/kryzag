//! OS notifications through `tauri-plugin-notification`.

use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

pub fn show(
    app: &AppHandle,
    title: &str,
    body: &str,
) -> Result<(), tauri_plugin_notification::Error> {
    app.notification().builder().title(title).body(body).show()
}
