//! Sound playback through `rodio`. Sounds are embedded in the binary so they
//! work in development and in bundles without resource paths.

use std::error::Error;
use std::io::Cursor;
use std::thread;

use rodio::{Decoder, OutputStream, Sink};

/// `assets/sounds/focus-complete.wav` (see `assets/sounds/README.md`).
const FOCUS_COMPLETE: &[u8] = include_bytes!("../../assets/sounds/focus-complete.wav");

/// Plays the focus-complete sound on a background thread. Failures, such as no
/// audio device, are logged and never block the caller.
pub fn play_focus_complete() {
    thread::spawn(|| {
        if let Err(error) = play(FOCUS_COMPLETE) {
            log::error!("focus sound failed: {error}");
        }
    });
}

fn play(sound: &'static [u8]) -> Result<(), Box<dyn Error>> {
    let (_stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;
    sink.append(Decoder::new(Cursor::new(sound))?);
    sink.sleep_until_end();
    Ok(())
}

#[cfg(test)]
mod tests {
    use rodio::Source;

    use super::*;

    #[test]
    fn embedded_focus_sound_decodes_as_wav() {
        let decoder = Decoder::new(Cursor::new(FOCUS_COMPLETE)).unwrap();

        assert_eq!(decoder.channels(), 2);
        assert_eq!(decoder.sample_rate(), 44_100);
        let duration = decoder.total_duration().expect("WAV has a known length");
        assert!(duration.as_millis() > 0, "sound is not empty");
    }
}
