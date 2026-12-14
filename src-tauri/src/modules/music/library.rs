//! Finds the tracks in the user's music folder.

use std::fs;
use std::path::{Path, PathBuf};

use lofty::prelude::*;

use super::domain::{TrackInfo, TrackTags, is_track};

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

/// The track's tags and length, read from its header only. A file whose
/// header can't be read still gets a title (its file name) and extension.
pub fn read_info(path: &Path) -> TrackInfo {
    let tags = match lofty::read_from_path(path) {
        Ok(file) => {
            let tag = file.primary_tag().or_else(|| file.first_tag());
            let text =
                |value: Option<std::borrow::Cow<'_, str>>| value.map(|value| value.into_owned());
            TrackTags {
                title: tag.and_then(|tag| text(tag.title())),
                artist: tag.and_then(|tag| text(tag.artist())),
                album: tag.and_then(|tag| text(tag.album())),
                duration_seconds: Some(file.properties().duration().as_secs()),
            }
        }
        Err(error) => {
            log::error!("could not read tags of {}: {error}", path.display());
            TrackTags::default()
        }
    };
    TrackInfo::new(path, tags)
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
            std::env::temp_dir().join(format!("kryzag-music-{name}-{}", std::process::id()));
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
    fn unreadable_file_still_has_a_title_and_extension() {
        let folder = temp_folder("info");
        let path = folder.join("Not Really Audio.mp3");
        fs::write(&path, b"not an mp3").unwrap();

        let info = read_info(&path);

        assert_eq!(info.title, "Not Really Audio");
        assert_eq!(info.extension, "mp3");
        assert_eq!(info.artist, None);
        assert_eq!(info.duration_seconds, None);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn reads_the_length_of_a_real_file() {
        // The bundled focus-complete sound is a short WAV with no tags.
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sounds/focus-complete.wav");

        let info = read_info(&path);

        assert_eq!(info.title, "focus-complete");
        assert_eq!(info.extension, "wav");
        assert_eq!(info.artist, None);
    }

    #[test]
    fn missing_folder_has_no_tracks() {
        let folder = temp_folder("missing");
        fs::remove_dir_all(&folder).unwrap();
        assert!(scan(&folder).is_empty());
    }
}
