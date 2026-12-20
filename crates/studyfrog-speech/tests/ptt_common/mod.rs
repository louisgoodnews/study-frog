//! Fakes for the push-to-talk tests (STORY-0324): a recorder and an adapter that return what they were given and count
//! their calls, and the helpers that run one event through the flow.

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::ptt_perform::{Recorder, Transcriber, perform};
use studyfrog_speech::ptt_state::{PttEvent, PttState, next};
use studyfrog_speech::stt_fault::SttFault;
use studyfrog_speech::stt_run::Transcript;

/// The model the user chose in these tests.
pub const CHOSEN: SpeechModel = SpeechModel::Parakeet;

/// A recorder that returns the given start and stop results and counts its stops.
pub struct FakeRecorder {
    /// What `start` returns.
    pub start: Result<(), String>,
    /// What `stop` returns.
    pub stop: Result<Option<PathBuf>, String>,
    /// How many times `stop` ran.
    pub stops: usize,
}

impl Recorder for FakeRecorder {
    fn start(&mut self) -> Result<(), String> {
        self.start.clone()
    }
    fn stop(&mut self) -> Result<Option<PathBuf>, String> {
        self.stops += 1;
        self.stop.clone()
    }
}

/// An adapter that returns a fixed result and counts its calls.
pub struct FakeAdapter {
    /// What `transcribe` returns.
    pub result: Result<Transcript, SttFault>,
    /// How many times `transcribe` ran.
    pub calls: usize,
}

impl Transcriber for FakeAdapter {
    fn transcribe(&mut self, _wav: &Path) -> Result<Transcript, SttFault> {
        self.calls += 1;
        self.result.clone()
    }
}

/// A recorder whose start succeeds and whose stop returns `stop`.
pub fn recorder(stop: Result<Option<PathBuf>, String>) -> FakeRecorder {
    FakeRecorder {
        start: Ok(()),
        stop,
        stops: 0,
    }
}

/// An adapter that returns `result`.
pub fn adapter(result: Result<Transcript, SttFault>) -> FakeAdapter {
    FakeAdapter { result, calls: 0 }
}

/// A transcript of "the answer", produced by Whisper when `fallback` is set, else by Parakeet.
pub fn transcript(fallback: bool) -> Transcript {
    Transcript {
        text: "the answer".to_owned(),
        model: if fallback {
            SpeechModel::Whisper
        } else {
            SpeechModel::Parakeet
        },
        fallback,
    }
}

/// A WAV path in the temp folder that exists, so the removal after transcription can be checked.
pub fn wav_file(name: &str) -> PathBuf {
    let file = format!("studyfrog-ptt-{name}-{}.wav", std::process::id());
    let path = std::env::temp_dir().join(file);
    assert!(
        fs::write(&path, b"RIFF").is_ok(),
        "the temp file was not written"
    );
    path
}

/// Applies `event` to `state`, runs the command it asks for against the fakes, and applies the event that comes back.
pub fn step<R: Recorder, T: Transcriber>(
    state: &PttState,
    event: PttEvent,
    rec: &mut R,
    tr: &mut T,
) -> PttState {
    let (after, command) = next(state, event, CHOSEN);
    match command {
        None => after,
        Some(command) => next(&after, perform(command, rec, tr), CHOSEN).0,
    }
}
