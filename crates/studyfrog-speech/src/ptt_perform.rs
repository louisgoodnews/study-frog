//! Runs one push-to-talk command against a recorder and a transcriber, and reports what happened as an event.
//! The two traits are the seams: the app passes the microphone and the adapter, the tests pass fakes.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ptt_state::{Finished, PttCommand, PttEvent};
use crate::stt_fault::SttFault;
use crate::stt_run::Transcript;

/// Records from the microphone: one command starts it, the next stops it.
pub trait Recorder {
    /// Starts recording. An error is the message to show.
    fn start(&mut self) -> Result<(), String>;
    /// Stops recording. `Ok(Some(path))` is a WAV file to transcribe; `Ok(None)` is a recording too short to keep.
    fn stop(&mut self) -> Result<Option<PathBuf>, String>;
}

/// Turns a recording file into text with the chosen model or its fallback.
pub trait Transcriber {
    /// Transcribes the WAV file at `wav`. An error is the fault to show.
    fn transcribe(&mut self, wav: &Path) -> Result<Transcript, SttFault>;
}

/// Runs `command` and returns the event it produces. A transcribed recording file is removed afterwards.
pub fn perform<R: Recorder, T: Transcriber>(
    command: PttCommand,
    recorder: &mut R,
    transcriber: &mut T,
) -> PttEvent {
    match command {
        PttCommand::Start => PttEvent::Started(recorder.start()),
        PttCommand::Finish(_) => PttEvent::Finished(finish(recorder, transcriber)),
    }
}

/// Stops the recording and transcribes it. A too-short recording is never handed to the transcriber.
fn finish<R: Recorder, T: Transcriber>(recorder: &mut R, transcriber: &mut T) -> Finished {
    match recorder.stop() {
        Err(message) => Finished::Failed(message),
        Ok(None) => Finished::TooShort,
        Ok(Some(wav)) => {
            let result = transcriber.transcribe(&wav);
            // The file is only needed for this transcription. A failed removal leaves a file; it is not an error.
            let _ = fs::remove_file(&wav);
            match result {
                Ok(done) => Finished::Text {
                    text: done.text,
                    model: done.model,
                    fallback: done.fallback,
                },
                Err(fault) => Finished::Speech(fault),
            }
        }
    }
}
