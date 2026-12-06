//! Runs one push-to-talk recording on its own thread: the thread opens the microphone, waits for the release (or
//! for the stop sender to be dropped), then writes the 16 kHz mono WAV file or discards a recording under 0.2 s.
//! The same shape as the transcription worker: a thread, a stop signal, and a channel for the result.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use crate::record_capture::open_default_input;
use crate::record_error::RecordError;
use crate::record_format::{TARGET_RATE, is_long_enough};
use crate::record_outcome::{RecordOutcome, RecordResult};
use crate::record_resample::{to_pcm16, to_target_rate};
use crate::record_wav::write_wav;

/// Starts a recording to `path` and returns at once. It runs until a message arrives on `stop` or `stop` is dropped
/// (the release). The result is sent on `results`; a dropped receiver means nobody waits, so the send is ignored.
pub fn record_in_background(
    path: PathBuf,
    stop: Receiver<()>,
    results: Sender<RecordResult>,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let result = record_with(open_default_input, &path, &stop);
        let _ = results.send(result);
    })
}

/// Records from the source `open` makes until `stop` fires, then writes or discards the recording.
/// `open` gets the sender for mono blocks and returns a guard (kept alive while recording) and the sample rate.
/// Used by `record_in_background` with the microphone; tests pass a fake source.
pub fn record_with<G, F>(open: F, path: &Path, stop: &Receiver<()>) -> RecordResult
where
    F: FnOnce(Sender<Vec<f32>>) -> Result<(G, u32), RecordError>,
{
    let (tx, rx) = mpsc::channel();
    let (guard, rate) = open(tx)?;
    // Blocks until the release. A dropped sender also ends the wait, so a vanished caller still stops the stream.
    let _ = stop.recv();
    drop(guard);
    let mono: Vec<f32> = rx.try_iter().flatten().collect();
    let pcm = to_pcm16(&to_target_rate(&mono, rate));
    finish(path, &pcm)
}

/// Writes `pcm` to `path` when it is long enough, else reports it as too short and writes nothing.
fn finish(path: &Path, pcm: &[i16]) -> RecordResult {
    let samples = pcm.len();
    if !is_long_enough(samples) {
        return Ok(RecordOutcome::TooShort { samples });
    }
    write_wav(path, pcm, TARGET_RATE).map_err(RecordError::Write)?;
    Ok(RecordOutcome::Saved {
        path: path.to_path_buf(),
        samples,
    })
}
