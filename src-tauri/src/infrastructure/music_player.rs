//! Background music playback through `rodio`. One thread owns the audio
//! output (it can't move between threads) and takes commands over a channel.
//! The module decides what to play and when; this adapter only plays it.

use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};

use crate::modules::music::domain::Playlist;

/// How often the thread checks whether the current track has finished.
const POLL_INTERVAL: Duration = Duration::from_millis(200);

pub enum PlayerCommand {
    /// Replaces the playlist and stops the current track.
    Load(Playlist),
    Play,
    Pause,
    Next,
    /// The folder changed: swap in its new tracks without interrupting the
    /// track that is playing (see `Playlist::with_tracks`).
    Update(Vec<PathBuf>, u64),
    /// Jumps to a track by its index in the loaded playlist.
    Select(usize),
    /// Player gain, 0.0–1.0.
    Volume(f32),
}

/// Reports the track that is now current (`None` with an empty playlist).
pub type TrackListener = Box<dyn Fn(Option<&Path>) + Send>;

#[derive(Clone)]
pub struct MusicPlayer(Sender<PlayerCommand>);

impl MusicPlayer {
    /// Starts the player thread. Audio device errors are logged; they never
    /// reach the caller.
    pub fn spawn(on_track: TrackListener) -> Self {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut player = Player::new(on_track);
            loop {
                match receiver.recv_timeout(POLL_INTERVAL) {
                    Ok(command) => player.handle(command),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                player.keep_playing();
            }
        });
        Self(sender)
    }

    pub fn send(&self, command: PlayerCommand) {
        if self.0.send(command).is_err() {
            log::error!("the music player thread has stopped");
        }
    }
}

struct Player {
    output: Option<(OutputStream, OutputStreamHandle, Sink)>,
    playlist: Playlist,
    /// Whether the current track has been queued on the sink.
    loaded: bool,
    playing: bool,
    volume: f32,
    on_track: TrackListener,
}

impl Player {
    fn new(on_track: TrackListener) -> Self {
        Self {
            output: None,
            playlist: Playlist::new(Vec::new(), 0),
            loaded: false,
            playing: false,
            volume: 1.0,
            on_track,
        }
    }

    fn handle(&mut self, command: PlayerCommand) {
        match command {
            PlayerCommand::Load(playlist) => {
                self.clear();
                self.playlist = playlist;
                self.announce();
            }
            PlayerCommand::Play => {
                self.playing = true;
                if let Some(sink) = self.sink() {
                    sink.play();
                }
            }
            PlayerCommand::Pause => {
                self.playing = false;
                if let Some((_, _, sink)) = &self.output {
                    sink.pause();
                }
            }
            PlayerCommand::Next => {
                self.clear();
                self.playlist.advance();
                self.announce();
            }
            PlayerCommand::Update(tracks, seed) => {
                self.playlist = self.playlist.with_tracks(tracks, seed);
            }
            PlayerCommand::Select(track) => {
                if self.playlist.select(track) {
                    self.clear();
                    self.announce();
                }
            }
            PlayerCommand::Volume(volume) => {
                self.volume = volume;
                if let Some((_, _, sink)) = &self.output {
                    sink.set_volume(volume);
                }
            }
        }
    }

    /// Queues the next track when the current one has finished. Unreadable
    /// files are skipped; if none can be played, playback stops.
    fn keep_playing(&mut self) {
        if !self.playing || self.playlist.is_empty() {
            return;
        }
        let Some(sink) = self.sink() else {
            self.playing = false;
            return;
        };
        if !sink.empty() {
            return;
        }
        for _ in 0..self.playlist.len() {
            if self.loaded {
                self.playlist.advance();
                self.announce();
            }
            let Some(path) = self.playlist.current().map(Path::to_path_buf) else {
                return;
            };
            self.loaded = true;
            match decode(&path) {
                Ok(source) => {
                    if let Some(sink) = self.sink() {
                        sink.append(source);
                        sink.play();
                    }
                    return;
                }
                Err(error) => log::error!("skipping track {}: {error}", path.display()),
            }
        }
        log::error!("no track in the music folder could be played");
        self.playing = false;
    }

    /// Drops the queued track, keeping the play/pause state.
    fn clear(&mut self) {
        self.loaded = false;
        if let Some((_, _, sink)) = &self.output {
            sink.clear();
            if self.playing {
                sink.play();
            }
        }
    }

    fn announce(&self) {
        (self.on_track)(self.playlist.current());
    }

    /// The sink, opening the audio output on first use. Retries on the next
    /// call if no device is available.
    fn sink(&mut self) -> Option<&Sink> {
        if self.output.is_none() {
            match open_output(self.volume) {
                Ok(output) => self.output = Some(output),
                Err(error) => {
                    log::error!("music output unavailable: {error}");
                    return None;
                }
            }
        }
        self.output.as_ref().map(|(_, _, sink)| sink)
    }
}

fn open_output(volume: f32) -> Result<(OutputStream, OutputStreamHandle, Sink), Box<dyn Error>> {
    let (stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;
    sink.set_volume(volume);
    Ok((stream, handle, sink))
}

fn decode(path: &Path) -> Result<Decoder<BufReader<File>>, Box<dyn Error>> {
    Ok(Decoder::new(BufReader::new(File::open(path)?))?)
}
