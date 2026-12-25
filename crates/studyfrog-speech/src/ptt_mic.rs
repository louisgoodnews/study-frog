//! The microphone side of push-to-talk (STORY-0324): starts the recorder thread and holds its stop signal until the
//! release. The recording in progress sits in one static slot, because each command arrives in its own call.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use crate::ptt_perform::Recorder;
use crate::record_background::record_in_background;
use crate::record_fault::{MicFailure, mic_fault, record_fault};
use crate::record_outcome::{RecordOutcome, RecordResult};

/// A recording in progress: dropping `stop` ends it, `results` carries its outcome, `thread` is joined after.
struct Capture {
    /// The stop signal. Dropping it is the release.
    stop: Sender<()>,
    /// The outcome of the recording, sent once the file is written or the recording is discarded.
    results: Receiver<RecordResult>,
    /// The thread that records.
    thread: JoinHandle<()>,
}

/// The recording in progress, if any. A new start replaces the slot, which ends an older recording.
static CAPTURE: Mutex<Option<Capture>> = Mutex::new(None);

/// Records the default microphone to one 16 kHz mono WAV file.
pub struct MicRecorder {
    /// The WAV file the recording is written to.
    pub wav: PathBuf,
}

impl Recorder for MicRecorder {
    fn start(&mut self) -> Result<(), String> {
        if let Some(dir) = self.wav.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| mic_fault(&MicFailure::Dir(e.to_string())).english)?;
        }
        let (stop, stop_rx) = channel();
        let (results, results_rx) = channel();
        let thread = record_in_background(self.wav.clone(), stop_rx, results);
        let mut slot = CAPTURE
            .lock()
            .map_err(|_| mic_fault(&MicFailure::Unavailable).english)?;
        *slot = Some(Capture {
            stop,
            results: results_rx,
            thread,
        });
        Ok(())
    }

    fn stop(&mut self) -> Result<Option<PathBuf>, String> {
        let taken = CAPTURE
            .lock()
            .map_err(|_| mic_fault(&MicFailure::Unavailable).english)?
            .take();
        let Capture {
            stop,
            results,
            thread,
        } = taken.ok_or_else(|| mic_fault(&MicFailure::NotStarted).english)?;
        drop(stop);
        let outcome = results
            .recv()
            .map_err(|_| mic_fault(&MicFailure::Stopped).english)?;
        let _ = thread.join();
        match outcome {
            Ok(RecordOutcome::Saved { path, .. }) => Ok(Some(path)),
            Ok(_) => Ok(None),
            Err(e) => Err(record_fault(&e).english),
        }
    }
}
