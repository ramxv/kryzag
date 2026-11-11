//! Focus music rules (P14): which files are tracks, the shuffled playlist, and
//! when music plays. Pure code, testable without audio or Tauri.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::modules::timer::domain::{Phase, TimerState};

/// File extensions the player can decode (rodio's wav, mp3, flac, vorbis and
/// AAC/MP4 decoders).
const SUPPORTED_EXTENSIONS: [&str; 7] = ["mp3", "flac", "ogg", "oga", "wav", "m4a", "aac"];

/// Volume used until the user chooses one, in percent.
pub const DEFAULT_VOLUME: u8 = 60;

pub fn is_track(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|supported| supported.eq_ignore_ascii_case(extension))
        })
}

/// Whether a changed path in the music folder can change its track list:
/// a track, or something without an extension (a subfolder, or a folder that
/// was removed). Cover images, playlists and download temp files such as
/// `song.mp3.part` don't.
pub fn affects_library(path: &Path) -> bool {
    is_track(path) || path.extension().is_none()
}

/// The name shown for a track: its file name without the extension.
pub fn track_title(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The file's extension in lowercase, such as "mp3", or "" when it has none.
pub fn track_extension(path: &Path) -> String {
    path.extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// What the UI shows for one track. Tags are optional: `title` falls back to
/// the file name, and the others are `None` when the file doesn't have them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInfo {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// Lowercase file extension, such as "mp3".
    pub extension: String,
    /// Whole seconds, when the file header states the length.
    pub duration_seconds: Option<u64>,
}

/// Tags read from a file; every field is optional.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TrackTags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_seconds: Option<u64>,
}

impl TrackInfo {
    /// Combines the file's path with whatever tags could be read. Blank tags
    /// count as missing, and a zero duration as unknown.
    pub fn new(path: &Path, tags: TrackTags) -> Self {
        let present = |text: Option<String>| {
            text.map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty())
        };
        Self {
            title: present(tags.title).unwrap_or_else(|| track_title(path)),
            artist: present(tags.artist),
            album: present(tags.album),
            extension: track_extension(path),
            duration_seconds: tags.duration_seconds.filter(|&seconds| seconds > 0),
        }
    }
}

/// Music plays only while a focus interval is running. It pauses when focus
/// is paused, during the transition countdown (so the focus-complete sound is
/// heard), during breaks (user decision, P14), at decision prompts and when no
/// session runs.
pub fn plays_during(state: &TimerState) -> bool {
    matches!(
        state,
        TimerState::Running {
            phase: Phase::Focus,
            ..
        }
    )
}

/// Stored music settings. `folder` is `None` until the user picks one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicSettings {
    pub folder: Option<String>,
    /// 0–100.
    pub volume: u8,
    /// False while the user has paused the music. Music still only plays during
    /// focus.
    pub enabled: bool,
}

impl Default for MusicSettings {
    fn default() -> Self {
        Self {
            folder: None,
            volume: DEFAULT_VOLUME,
            enabled: true,
        }
    }
}

/// Converts the 0–100 setting to a player gain. Squared so the slider feels
/// even to the ear.
pub fn gain(volume: u8) -> f32 {
    let linear = f32::from(volume.min(100)) / 100.0;
    linear * linear
}

/// Tracks in a shuffled order that loops forever.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    tracks: Vec<PathBuf>,
    order: Vec<usize>,
    position: usize,
}

impl Playlist {
    pub fn new(tracks: Vec<PathBuf>, seed: u64) -> Self {
        let order = shuffled_order(tracks.len(), seed);
        Self {
            tracks,
            order,
            position: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub fn current(&self) -> Option<&Path> {
        self.order
            .get(self.position)
            .map(|&index| self.tracks[index].as_path())
    }

    /// Makes `track` (an index into the tracks as given to `new`) current.
    /// The shuffled order continues from there. Returns false for an index
    /// that doesn't exist.
    pub fn select(&mut self, track: usize) -> bool {
        match self.order.iter().position(|&index| index == track) {
            Some(position) => {
                self.position = position;
                true
            }
            None => false,
        }
    }

    /// The same playlist with a new set of tracks (the folder changed), in a
    /// new shuffled order. The current track stays current so playback isn't
    /// interrupted. If it was removed, the next `advance` starts the new order
    /// from its first track.
    pub fn with_tracks(&self, tracks: Vec<PathBuf>, seed: u64) -> Self {
        let current = self.current().map(Path::to_path_buf);
        let mut playlist = Self::new(tracks, seed);
        let Some(current) = current else {
            return playlist;
        };
        match playlist.tracks.iter().position(|track| *track == current) {
            Some(index) => {
                let at = playlist
                    .order
                    .iter()
                    .position(|&entry| entry == index)
                    .expect("the order is a permutation of the tracks");
                playlist.order.swap(0, at);
            }
            None => playlist.position = playlist.order.len().saturating_sub(1),
        }
        playlist
    }

    /// Moves to the next track, wrapping around to the first after the last.
    pub fn advance(&mut self) {
        if !self.order.is_empty() {
            self.position = (self.position + 1) % self.order.len();
        }
    }
}

/// A permutation of `0..len` (Fisher–Yates with a small xorshift generator,
/// so no extra crate is needed). The same seed gives the same order.
fn shuffled_order(len: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    let mut state = seed | 1;
    for last in (1..len).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let pick = (state % (last as u64 + 1)) as usize;
        order.swap(last, pick);
    }
    order
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn supported_extensions_are_tracks() {
        for name in [
            "a.mp3", "b.FLAC", "c.ogg", "d.oga", "e.wav", "f.m4a", "g.aac",
        ] {
            assert!(is_track(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn other_files_are_not_tracks() {
        for name in [
            "cover.jpg",
            "notes.txt",
            "playlist.m3u",
            "noextension",
            ".mp3",
        ] {
            assert!(!is_track(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn extension_is_lowercase_and_empty_when_missing() {
        assert_eq!(track_extension(Path::new("/music/Song.FLAC")), "flac");
        assert_eq!(track_extension(Path::new("/music/noextension")), "");
    }

    #[test]
    fn track_info_uses_tags_when_present() {
        let info = TrackInfo::new(
            Path::new("/music/01 track.mp3"),
            TrackTags {
                title: Some("Weightless".into()),
                artist: Some("Marconi Union".into()),
                album: Some("Weightless".into()),
                duration_seconds: Some(480),
            },
        );
        assert_eq!(
            info,
            TrackInfo {
                title: "Weightless".into(),
                artist: Some("Marconi Union".into()),
                album: Some("Weightless".into()),
                extension: "mp3".into(),
                duration_seconds: Some(480),
            }
        );
    }

    #[test]
    fn track_info_falls_back_to_the_file_name() {
        let info = TrackInfo::new(
            Path::new("/music/Rain Sounds.ogg"),
            TrackTags {
                title: Some("   ".into()),
                artist: Some(String::new()),
                album: None,
                duration_seconds: Some(0),
            },
        );
        assert_eq!(info.title, "Rain Sounds");
        assert_eq!(info.artist, None);
        assert_eq!(info.extension, "ogg");
        assert_eq!(info.duration_seconds, None);
    }

    #[test]
    fn library_changes_are_tracks_and_folders() {
        assert!(affects_library(Path::new("/music/new.mp3")));
        assert!(affects_library(Path::new("/music/Album")));
        assert!(!affects_library(Path::new("/music/cover.jpg")));
        assert!(!affects_library(Path::new("/music/new.mp3.part")));
    }

    #[test]
    fn title_drops_folder_and_extension() {
        assert_eq!(
            track_title(Path::new("/music/Rain Sounds.mp3")),
            "Rain Sounds"
        );
    }

    #[test]
    fn shuffle_is_a_permutation() {
        for len in [0, 1, 2, 7, 50] {
            let mut order = shuffled_order(len, 42);
            order.sort_unstable();
            assert_eq!(order, (0..len).collect::<Vec<_>>());
        }
    }

    #[test]
    fn shuffle_depends_on_the_seed() {
        assert_eq!(shuffled_order(20, 7), shuffled_order(20, 7));
        assert_ne!(shuffled_order(20, 7), shuffled_order(20, 8));
    }

    #[test]
    fn playlist_visits_every_track_then_loops() {
        let mut playlist = Playlist::new(paths(&["a.mp3", "b.mp3", "c.mp3"]), 3);
        let first = playlist.current().unwrap().to_path_buf();
        let mut seen = vec![first.clone()];
        for _ in 0..2 {
            playlist.advance();
            seen.push(playlist.current().unwrap().to_path_buf());
        }
        seen.sort();
        assert_eq!(seen, paths(&["a.mp3", "b.mp3", "c.mp3"]));

        playlist.advance();
        assert_eq!(playlist.current().unwrap(), first);
    }

    #[test]
    fn selecting_a_track_makes_it_current_and_the_order_continues() {
        let tracks = paths(&["a.mp3", "b.mp3", "c.mp3", "d.mp3"]);
        let mut playlist = Playlist::new(tracks.clone(), 11);
        assert!(playlist.select(2));
        assert_eq!(playlist.current().unwrap(), tracks[2]);

        let mut seen = vec![tracks[2].clone()];
        for _ in 0..3 {
            playlist.advance();
            seen.push(playlist.current().unwrap().to_path_buf());
        }
        seen.sort();
        assert_eq!(seen, tracks);
    }

    #[test]
    fn selecting_a_missing_track_changes_nothing() {
        let mut playlist = Playlist::new(paths(&["a.mp3", "b.mp3"]), 5);
        let before = playlist.current().unwrap().to_path_buf();
        assert!(!playlist.select(2));
        assert_eq!(playlist.current().unwrap(), before);
    }

    #[test]
    fn empty_playlist_has_no_current_track() {
        let mut playlist = Playlist::new(Vec::new(), 1);
        playlist.advance();
        assert!(playlist.is_empty());
        assert_eq!(playlist.current(), None);
    }

    #[test]
    fn new_tracks_keep_the_current_one_playing() {
        let mut playlist = Playlist::new(paths(&["a.mp3", "b.mp3", "c.mp3"]), 5);
        playlist.advance();
        let current = playlist.current().unwrap().to_path_buf();

        let mut updated = playlist.with_tracks(paths(&["a.mp3", "b.mp3", "c.mp3", "d.mp3"]), 9);

        assert_eq!(updated.current(), Some(current.as_path()));
        let mut seen = vec![current];
        for _ in 0..3 {
            updated.advance();
            seen.push(updated.current().unwrap().to_path_buf());
        }
        seen.sort();
        assert_eq!(seen, paths(&["a.mp3", "b.mp3", "c.mp3", "d.mp3"]));
    }

    #[test]
    fn removing_the_current_track_continues_with_the_new_order() {
        let playlist = Playlist::new(paths(&["a.mp3", "b.mp3"]), 5);
        let removed = playlist.current().unwrap().to_path_buf();
        let remaining: Vec<PathBuf> = paths(&["a.mp3", "b.mp3", "c.mp3"])
            .into_iter()
            .filter(|track| *track != removed)
            .collect();

        let mut updated = playlist.with_tracks(remaining.clone(), 9);
        updated.advance();

        let first = Playlist::new(remaining, 9).current().unwrap().to_path_buf();
        assert_eq!(updated.current(), Some(first.as_path()));
    }

    #[test]
    fn tracks_added_to_an_empty_playlist_start_from_the_first() {
        let empty = Playlist::new(Vec::new(), 1);
        let updated = empty.with_tracks(paths(&["a.mp3"]), 2);
        assert_eq!(updated.current(), Some(Path::new("a.mp3")));
    }

    #[test]
    fn music_plays_only_during_running_focus() {
        let at = Instant::now();
        let remaining = Duration::from_secs(10);
        assert!(plays_during(&TimerState::Running {
            phase: Phase::Focus,
            ends_at: at
        }));
        let silent = [
            TimerState::Idle,
            TimerState::Paused {
                phase: Phase::Focus,
                remaining,
            },
            TimerState::Running {
                phase: Phase::TransitionCountdown,
                ends_at: at,
            },
            TimerState::CountdownPausedDecision { remaining },
            TimerState::Running {
                phase: Phase::Break,
                ends_at: at,
            },
            TimerState::Paused {
                phase: Phase::Break,
                remaining,
            },
            TimerState::AwaitingDecision,
            TimerState::SaveOrDiscard,
            TimerState::Ended,
        ];
        for state in silent {
            assert!(!plays_during(&state), "{state:?}");
        }
    }

    #[test]
    fn gain_is_squared_and_clamped() {
        assert_eq!(gain(0), 0.0);
        assert_eq!(gain(50), 0.25);
        assert_eq!(gain(100), 1.0);
        assert_eq!(gain(200), 1.0);
    }
}
