//! Music state shared by the commands, the player and the timer follower.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::domain::{self, MusicSettings, Playlist, TrackInfo};
use super::library;
use crate::infrastructure::music_player::{MusicPlayer, PlayerCommand};
use crate::shared::error::AppError;

/// What the UI shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicView {
    pub folder: Option<String>,
    pub volume: u8,
    pub enabled: bool,
    pub track_count: usize,
    /// Every track in the folder, in folder order, with its metadata.
    pub tracks: Vec<TrackInfo>,
    /// The current track, if any.
    pub track: Option<TrackInfo>,
    /// Index of the current track in `tracks`.
    pub current: Option<usize>,
    /// Whether music is playing right now (on, with tracks, during focus).
    pub playing: bool,
}

/// A track in the loaded folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub path: PathBuf,
    pub info: TrackInfo,
}

impl Track {
    pub fn new(path: PathBuf, info: TrackInfo) -> Self {
        Self { path, info }
    }
}

/// The playback decision, kept apart from the player so it can be tested.
#[derive(Debug, Default)]
pub struct MusicStatus {
    pub settings: MusicSettings,
    /// The folder's tracks, in the order the playlist was loaded with.
    pub tracks: Vec<Track>,
    pub current: Option<usize>,
    focus_running: bool,
    /// What the player was last told.
    playing: bool,
}

impl MusicStatus {
    pub fn new(settings: MusicSettings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    /// Records whether focus is running and returns the command that brings
    /// the player in line, if anything changed.
    pub fn sync(&mut self, focus_running: bool) -> Option<PlayerCommand> {
        self.focus_running = focus_running;
        let wanted = self.settings.enabled && !self.tracks.is_empty() && focus_running;
        if wanted == self.playing {
            return None;
        }
        self.playing = wanted;
        Some(if wanted {
            PlayerCommand::Play
        } else {
            PlayerCommand::Pause
        })
    }

    pub fn view(&self) -> MusicView {
        MusicView {
            folder: self.settings.folder.clone(),
            volume: self.settings.volume,
            enabled: self.settings.enabled,
            track_count: self.tracks.len(),
            tracks: self.tracks.iter().map(|track| track.info.clone()).collect(),
            track: self
                .current
                .and_then(|index| self.tracks.get(index))
                .map(|track| track.info.clone()),
            current: self.current,
            playing: self.playing,
        }
    }
}

pub struct Music {
    status: Mutex<MusicStatus>,
    player: MusicPlayer,
}

impl Music {
    pub fn new(settings: MusicSettings, player: MusicPlayer) -> Self {
        player.send(PlayerCommand::Volume(domain::gain(settings.volume)));
        Self {
            status: Mutex::new(MusicStatus::new(settings)),
            player,
        }
    }

    pub fn view(&self) -> Result<MusicView, AppError> {
        Ok(self.lock()?.view())
    }

    /// Scans `folder` and plays its tracks from now on.
    pub fn load_folder(&self, folder: &Path) -> Result<MusicView, AppError> {
        let paths = library::scan(folder);
        // Read the metadata before taking the lock: it touches every file.
        let tracks: Vec<Track> = paths
            .iter()
            .map(|path| Track::new(path.clone(), library::read_info(path)))
            .collect();
        let mut status = self.lock()?;
        status.settings.folder = Some(folder.to_string_lossy().into_owned());
        status.tracks = tracks;
        status.current = None;
        self.player
            .send(PlayerCommand::Load(Playlist::new(paths, seed())));
        self.resync(&mut status);
        Ok(status.view())
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<MusicView, AppError> {
        let mut status = self.lock()?;
        status.settings.enabled = enabled;
        self.resync(&mut status);
        Ok(status.view())
    }

    pub fn set_volume(&self, volume: u8) -> Result<MusicView, AppError> {
        let mut status = self.lock()?;
        status.settings.volume = volume.min(100);
        self.player
            .send(PlayerCommand::Volume(domain::gain(status.settings.volume)));
        Ok(status.view())
    }

    pub fn next(&self) {
        self.player.send(PlayerCommand::Next);
    }

    /// Rescans the folder after it changed on disk (`changed` lists the paths
    /// the watcher reported). Tags already read are reused except for changed
    /// files. The playing track keeps playing. Returns the new view, or `None`
    /// when the track list is the same.
    pub fn refresh(&self, changed: &[PathBuf]) -> Result<Option<MusicView>, AppError> {
        let (folder, old) = {
            let status = self.lock()?;
            match &status.settings.folder {
                Some(folder) => (folder.clone(), status.tracks.clone()),
                None => return Ok(None),
            }
        };
        let paths = library::scan(Path::new(&folder));
        let tracks = merge_tracks(&paths, &old, changed, library::read_info);

        let mut status = self.lock()?;
        // The user picked another folder while this one was being scanned.
        if status.settings.folder.as_deref() != Some(folder.as_str()) || status.tracks == tracks {
            return Ok(None);
        }
        let current = status
            .current
            .and_then(|index| status.tracks.get(index))
            .map(|track| track.path.clone());
        status.current =
            current.and_then(|current| tracks.iter().position(|track| track.path == current));
        status.tracks = tracks;
        self.player.send(PlayerCommand::Update(paths, seed()));
        self.resync(&mut status);
        Ok(Some(status.view()))
    }

    /// Jumps to the track at `index` in `MusicView::tracks` and switches music
    /// on, so picking a track while paused plays it during focus.
    pub fn select(&self, index: usize) -> Result<MusicView, AppError> {
        let mut status = self.lock()?;
        if index >= status.tracks.len() {
            return Err(AppError::validation(
                "music.unknown_track",
                "That track is no longer in the music folder.",
            ));
        }
        status.current = Some(index);
        status.settings.enabled = true;
        self.player.send(PlayerCommand::Select(index));
        self.resync(&mut status);
        Ok(status.view())
    }

    /// Follows the timer: plays only while focus is running. Returns the new
    /// view when playback started or stopped.
    pub fn follow_timer(&self, focus_running: bool) -> Option<MusicView> {
        let mut status = match self.status.lock() {
            Ok(status) => status,
            Err(error) => {
                log::error!("could not read the music state: {error}");
                return None;
            }
        };
        let command = status.sync(focus_running)?;
        self.player.send(command);
        Some(status.view())
    }

    /// Records the player's current track and returns the new view.
    pub fn set_track(&self, track: Option<&Path>) -> Result<MusicView, AppError> {
        let mut status = self.lock()?;
        status.current =
            track.and_then(|track| status.tracks.iter().position(|known| known.path == track));
        Ok(status.view())
    }

    fn resync(&self, status: &mut MusicStatus) {
        let focus_running = status.focus_running;
        if let Some(command) = status.sync(focus_running) {
            self.player.send(command);
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, MusicStatus>, AppError> {
        self.status.lock().map_err(AppError::internal)
    }
}

/// The tracks for `paths`, reusing what is known about unchanged files and
/// reading the rest with `read`.
fn merge_tracks(
    paths: &[PathBuf],
    old: &[Track],
    changed: &[PathBuf],
    read: impl Fn(&Path) -> TrackInfo,
) -> Vec<Track> {
    let known: HashMap<&Path, &TrackInfo> = old
        .iter()
        .map(|track| (track.path.as_path(), &track.info))
        .collect();
    paths
        .iter()
        .map(|path| {
            let info = match known.get(path.as_path()) {
                Some(info) if !changed.contains(path) => (*info).clone(),
                _ => read(path),
            };
            Track::new(path.clone(), info)
        })
        .collect()
}

/// A different shuffle each time a folder is loaded.
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |elapsed| elapsed.as_nanos() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> MusicStatus {
        let mut status = MusicStatus::new(MusicSettings::default());
        status.tracks = ["a.mp3", "b.mp3", "c.mp3"]
            .into_iter()
            .map(|name| {
                let path = PathBuf::from(name);
                let info = TrackInfo::new(&path, domain::TrackTags::default());
                Track::new(path, info)
            })
            .collect();
        status
    }

    fn is_play(command: Option<PlayerCommand>) -> bool {
        matches!(command, Some(PlayerCommand::Play))
    }

    fn is_pause(command: Option<PlayerCommand>) -> bool {
        matches!(command, Some(PlayerCommand::Pause))
    }

    #[test]
    fn plays_when_focus_starts_and_pauses_when_it_stops() {
        let mut status = ready();
        assert!(is_play(status.sync(true)));
        assert!(status.view().playing);
        assert!(is_pause(status.sync(false)));
        assert!(!status.view().playing);
    }

    #[test]
    fn sends_nothing_while_unchanged() {
        let mut status = ready();
        assert!(status.sync(false).is_none());
        status.sync(true);
        assert!(status.sync(true).is_none());
    }

    #[test]
    fn switched_off_music_stays_silent_during_focus() {
        let mut status = ready();
        status.settings.enabled = false;
        assert!(status.sync(true).is_none());
        assert!(!status.view().playing);
    }

    #[test]
    fn turning_music_off_mid_focus_pauses_it() {
        let mut status = ready();
        status.sync(true);
        status.settings.enabled = false;
        assert!(is_pause(status.sync(true)));
    }

    #[test]
    fn no_tracks_means_no_playback() {
        let mut status = MusicStatus::new(MusicSettings::default());
        assert!(status.sync(true).is_none());
    }

    #[test]
    fn view_includes_the_current_track_metadata() {
        let mut status = ready();
        status.current = Some(1);
        let view = status.view();
        assert_eq!(
            view.track.as_ref().map(|track| track.title.as_str()),
            Some("b")
        );
        assert_eq!(view.track.map(|track| track.extension), Some("mp3".into()));
    }

    fn info(title: &str) -> TrackInfo {
        TrackInfo {
            title: title.into(),
            artist: None,
            album: None,
            extension: "mp3".into(),
            duration_seconds: None,
        }
    }

    #[test]
    fn merge_reuses_known_tags_and_reads_new_or_changed_files() {
        let old = vec![
            Track::new("a.mp3".into(), info("A (known)")),
            Track::new("b.mp3".into(), info("B (known)")),
            Track::new("gone.mp3".into(), info("Gone")),
        ];
        let paths: Vec<PathBuf> = vec!["a.mp3".into(), "b.mp3".into(), "new.mp3".into()];
        let changed: Vec<PathBuf> = vec!["b.mp3".into(), "new.mp3".into()];

        let tracks = merge_tracks(&paths, &old, &changed, |path| {
            info(&format!("{} (read)", path.display()))
        });

        let titles: Vec<&str> = tracks
            .iter()
            .map(|track| track.info.title.as_str())
            .collect();
        assert_eq!(titles, ["A (known)", "b.mp3 (read)", "new.mp3 (read)"]);
    }

    #[test]
    fn view_serializes_camel_case() {
        let value = serde_json::to_value(ready().view()).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "folder": null,
                "volume": 60,
                "enabled": true,
                "trackCount": 3,
                "tracks": [
                    {"title": "a", "artist": null, "album": null, "extension": "mp3", "durationSeconds": null},
                    {"title": "b", "artist": null, "album": null, "extension": "mp3", "durationSeconds": null},
                    {"title": "c", "artist": null, "album": null, "extension": "mp3", "durationSeconds": null},
                ],
                "track": null,
                "current": null,
                "playing": false,
            })
        );
    }
}
