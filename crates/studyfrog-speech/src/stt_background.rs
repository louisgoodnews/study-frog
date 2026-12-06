//! Runs one transcription on its own thread and sends the result back on a channel, so the UI thread never waits.
//! The same shape as the application's worker: a thread, a channel, and a message for the result.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use crate::choice::SpeechModel;
use crate::stt_args::Language;
use crate::stt_model::SttPaths;
use crate::stt_run::{SttResult, transcribe};

/// Starts a transcription and returns at once. The result is sent on `results` when the recognizer has finished.
/// If the receiver is gone, the result is dropped: nothing is waiting for it, so the send error is ignored on purpose.
pub fn transcribe_in_background(
    paths: SttPaths,
    chosen: SpeechModel,
    language: Language,
    wav: PathBuf,
    results: Sender<SttResult>,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let result = transcribe(&paths, chosen, language, &wav);
        let _ = results.send(result);
    })
}
