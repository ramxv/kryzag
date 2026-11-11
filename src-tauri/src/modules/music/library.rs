//! Finds the tracks in the user's music folder.

use std::fs;
use std::path::{Path, PathBuf};

use super::domain::is_track;

/// How deep to look into subfolders, so a huge tree can't stall the app.
const MAX_DEPTH: usize = 4;

/// Every supported track under `folder` (subfolders included), sorted by
/// path. Unreadable entries are skipped and logged.
pub fn scan(folder: &Path) -> Vec<PathBuf> {
    let mut tracks = Vec::new();
    collect(folder, 0, &mut tracks);
    tracks.sort();
    tracks
}

fn collect(folder: &Path, depth: usize, tracks: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            log::error!("could not read music folder {}: {error}", folder.display());
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if depth < MAX_DEPTH {
                collect(&path, depth + 1, tracks);
            }
        } else if is_track(&path) {
            tracks.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty folder under the system temp directory.
    fn temp_folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("kryos-music-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn scan_finds_tracks_in_subfolders_and_ignores_other_files() {
        let folder = temp_folder("scan");
        fs::create_dir_all(folder.join("album")).unwrap();
        for file in [
            "b.mp3",
            "a.flac",
            "cover.jpg",
            "album/c.ogg",
            "album/notes.txt",
        ] {
            fs::write(folder.join(file), b"").unwrap();
        }

        let tracks = scan(&folder);

        assert_eq!(
            tracks,
            vec![
                folder.join("a.flac"),
                folder.join("album/c.ogg"),
                folder.join("b.mp3"),
            ]
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn missing_folder_has_no_tracks() {
        let folder = temp_folder("missing");
        fs::remove_dir_all(&folder).unwrap();
        assert!(scan(&folder).is_empty());
    }
}
