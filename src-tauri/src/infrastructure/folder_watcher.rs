//! Watches a folder tree for changes (inotify on Linux) and reports the
//! changed paths in batches. The debouncer waits for activity to settle, so a
//! file being copied, or saved as a temp file and renamed, arrives as one
//! batch instead of many half-finished events.

use std::path::{Path, PathBuf};
use std::time::Duration;

use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, Debouncer, new_debouncer};

/// How long the folder must be quiet before a batch is reported.
const SETTLE: Duration = Duration::from_millis(1500);

/// Stops watching when dropped.
pub struct FolderWatcher(#[allow(dead_code)] Debouncer<RecommendedWatcher>);

/// Starts watching `folder` and its subfolders. `on_change` runs on the
/// watcher's thread with the paths that changed.
pub fn watch(
    folder: &Path,
    on_change: impl Fn(Vec<PathBuf>) + Send + 'static,
) -> Result<FolderWatcher, notify_debouncer_mini::notify::Error> {
    let mut debouncer = new_debouncer(SETTLE, move |result: DebounceEventResult| match result {
        Ok(events) => on_change(events.into_iter().map(|event| event.path).collect()),
        Err(error) => log::error!("music folder watch error: {error}"),
    })?;
    debouncer
        .watcher()
        .watch(folder, RecursiveMode::Recursive)?;
    Ok(FolderWatcher(debouncer))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn reports_a_new_file_in_a_subfolder() {
        let folder = std::env::temp_dir().join(format!("kryzag-watch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("album")).unwrap();
        let (sender, receiver) = mpsc::channel();
        let _watcher = watch(&folder, move |paths| {
            let _ = sender.send(paths);
        })
        .unwrap();

        let added = folder.join("album/new.mp3");
        fs::write(&added, b"").unwrap();

        // Waits for the settled batch (about 1.5 s), not a fixed sleep. The
        // folder itself can arrive in an earlier batch, so read until the file does.
        loop {
            let paths = receiver
                .recv_timeout(Duration::from_secs(10))
                .expect("the new file should be reported");
            if paths.contains(&added) {
                break;
            }
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}
