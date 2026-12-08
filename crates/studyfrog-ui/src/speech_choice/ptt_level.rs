//! The level of the last push-to-talk recording (STORY-0323). The WAV file is removed after it is transcribed, so the
//! level is read from the file as it is saved and kept here. The control protocol reports it, so a silent microphone
//! can be told apart from a recording the model could not read.

use std::path::PathBuf;
use std::sync::Mutex;

use studyfrog_speech::ptt_mic::MicRecorder;
use studyfrog_speech::ptt_perform::Recorder;

/// How loud a recording is: its number of 16-bit samples (16 kHz mono), the largest absolute sample, and the mean level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    /// Number of samples in the file.
    pub samples: usize,
    /// The largest absolute sample value, from 0 to 32768.
    pub peak: i32,
    /// The root mean square of the samples.
    pub rms: f64,
}

/// The level of the last saved recording, or `None` after [`clear`].
static LAST: Mutex<Option<Level>> = Mutex::new(None);

/// The level of the last saved recording, or `None` since the last [`clear`] or before any.
pub fn last() -> Option<Level> {
    LAST.lock().ok().and_then(|g| *g)
}

/// Forgets the last level, so a later report cannot show an earlier recording.
pub fn clear() {
    if let Ok(mut g) = LAST.lock() {
        *g = None;
    }
}

/// The level of a WAV file's 16-bit samples: everything after its `data` chunk header. `None` when there is no
/// `data` chunk.
pub fn of_wav(bytes: &[u8]) -> Option<Level> {
    let at = bytes.windows(4).position(|w| w == b"data")? + 8;
    let body = bytes.get(at..)?;
    let samples: Vec<i32> = body
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| i32::from(i16::from_le_bytes([c[0], c[1]])))
        .collect();
    let peak = samples.iter().map(|s| s.abs()).max().unwrap_or(0);
    let square: f64 = samples.iter().map(|s| f64::from(*s).powi(2)).sum();
    let rms = if samples.is_empty() {
        0.0
    } else {
        (square / samples.len() as f64).sqrt()
    };
    Some(Level {
        samples: samples.len(),
        peak,
        rms,
    })
}

/// Keeps `level` as the last one.
fn store(level: Level) {
    if let Ok(mut g) = LAST.lock() {
        *g = Some(level);
    }
}

/// The microphone recorder, which keeps the level of each recording it saves.
pub struct Measured(pub MicRecorder);

impl Recorder for Measured {
    fn start(&mut self) -> Result<(), String> {
        self.0.start()
    }

    fn stop(&mut self) -> Result<Option<PathBuf>, String> {
        let saved = self.0.stop()?;
        let bytes = saved.as_deref().and_then(|p| std::fs::read(p).ok());
        if let Some(level) = bytes.as_deref().and_then(of_wav) {
            store(level);
        }
        Ok(saved)
    }
}
