//! The state of the push-to-talk button (STORY-0324): idle, recording, transcribing, done, too short or failed.
//! Pure: no microphone, no file, no GUI. `next` says what the button shows and which command the executor runs.

use crate::choice::SpeechModel;
use crate::stt_fault::SttFault;

/// Where the button is in one hold and release.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PttState {
    /// Nothing is happening; the button can be held.
    #[default]
    Idle,
    /// The button is held and the microphone records.
    Recording,
    /// The button was released and the recording is being transcribed.
    Transcribing,
    /// A transcript is ready. Holds the text, the model that ran and whether it was the fallback.
    Done {
        /// The recognised text.
        text: String,
        /// The model that produced the text.
        model: SpeechModel,
        /// True when the chosen model could not load and the fallback ran.
        fallback: bool,
    },
    /// The recording was shorter than 0.2 seconds, so nothing was transcribed.
    TooShort,
    /// The recording or the transcription failed. Holds the message to show.
    Failed(String),
}

/// What the finished work produced: a transcript, a discarded recording, or a failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finished {
    /// A transcript and the model that produced it.
    Text {
        /// The recognised text.
        text: String,
        /// The model that ran.
        model: SpeechModel,
        /// True when the fallback ran.
        fallback: bool,
    },
    /// The recording was too short to keep; nothing was transcribed.
    TooShort,
    /// The recording failed. Holds the message to show.
    Failed(String),
    /// The transcription failed. The UI turns the fault into its message in the interface language.
    Speech(SttFault),
}

/// Something that happened to the button: a user action, or the result of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PttEvent {
    /// The button was pressed and is held down.
    Pressed,
    /// The button was released.
    Released,
    /// The recording started (`Ok`), or could not start (`Err`, holding the message).
    Started(Result<(), String>),
    /// The recording was stopped and transcribed, or discarded, or failed.
    Finished(Finished),
}

/// A command the executor runs for the button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PttCommand {
    /// Start recording the microphone.
    Start,
    /// Stop recording and transcribe what was captured with the chosen model (the fallback applies inside).
    Finish(SpeechModel),
}

/// Moves the button for one event. Returns the new state and the command to run, if any.
/// A press is ignored while a recording runs or is transcribed; a release counts only during a recording.
pub fn next(
    state: &PttState,
    event: PttEvent,
    chosen: SpeechModel,
) -> (PttState, Option<PttCommand>) {
    match event {
        PttEvent::Pressed if can_record(state) => (PttState::Recording, Some(PttCommand::Start)),
        PttEvent::Released if *state == PttState::Recording => {
            (PttState::Transcribing, Some(PttCommand::Finish(chosen)))
        }
        PttEvent::Started(Err(message)) => (PttState::Failed(message), None),
        PttEvent::Finished(done) => (from_finished(done), None),
        _ => (state.clone(), None),
    }
}

/// Whether a press may start a recording: not while one runs or is being transcribed.
fn can_record(state: &PttState) -> bool {
    !matches!(state, PttState::Recording | PttState::Transcribing)
}

/// The state a finished result leaves the button in.
fn from_finished(done: Finished) -> PttState {
    match done {
        Finished::Text {
            text,
            model,
            fallback,
        } => PttState::Done {
            text,
            model,
            fallback,
        },
        Finished::TooShort => PttState::TooShort,
        Finished::Failed(message) => PttState::Failed(message),
        Finished::Speech(fault) => PttState::Failed(fault.english),
    }
}
