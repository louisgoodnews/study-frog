//! The state of the card's read-aloud control (STORY-0272): idle, reading, playing, no voice, or failed. Pure: no
//! runtime, no audio device, no file. `next` says what the control shows and which command the executor runs.

use crate::model::ModelState;
use crate::read_fault::{ReadFault, fault_of, no_voice_fault};
use crate::runner::SpeechError;
use crate::wav::Clip;

/// Where the control is in one read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ReadState {
    /// Nothing is happening; the control can be used.
    #[default]
    Idle,
    /// The text is being synthesised; the control shows Stop.
    Reading,
    /// The clip is playing; the control shows Stop.
    Playing,
    /// The voice is not installed; the control is disabled with a message and the card shows its text.
    NoVoice,
    /// The read failed; holds the message to show.
    Failed(String),
}

/// Why a synthesis failed, as the control reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadFailure {
    /// The voice model is not installed. Not an error: the control shows its no-voice state.
    NoVoice,
    /// A failure with its catalogue key, arguments, and English fallback.
    Fault(ReadFault),
    /// Anything else, with the message to show.
    Other(String),
}

/// Something that happened to the control: a press, a stop, the synthesis result, or the end of playback.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadEvent {
    /// The control was pressed; holds the text to read and the voice check made for it.
    Start {
        /// The English text of the card.
        text: String,
        /// The voice model's presence, checked just before the press.
        voice: ModelState,
    },
    /// The Stop control was pressed.
    Stop,
    /// The synthesis finished (`Ok`, holding the clip) or failed.
    Synthesised(Result<Clip, ReadFailure>),
    /// The clip played to its end.
    Finished,
}

/// What the executor does for a transition.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadCommand {
    /// Synthesise this text on the worker thread.
    Synthesise(String),
    /// Play this clip from memory, replacing whatever is playing.
    Play(Clip),
    /// Stop the audio now and drop anything queued.
    Stop,
}

/// The message shown when the voice is not installed. The card keeps its text.
pub const NO_VOICE_MESSAGE: &str = "Read aloud needs the English voice, which is not installed. Install it in the setup wizard's speech section.";

/// The reason the control is disabled, or `None` when it can be used.
pub fn disabled_reason(voice: &ModelState) -> Option<&'static str> {
    match voice {
        ModelState::Installed => None,
        ModelState::Missing(_) => Some(NO_VOICE_MESSAGE),
    }
}

/// The fault disabling the control when the voice is missing, or `None` when it can be used.
pub fn disabled_fault(voice: &ModelState) -> Option<ReadFault> {
    match voice {
        ModelState::Installed => None,
        ModelState::Missing(_) => Some(no_voice_fault()),
    }
}

/// Maps a speech error to the control's failure. A missing model is the no-voice state, never an error.
pub fn failure_of(err: &SpeechError) -> ReadFailure {
    match err {
        SpeechError::ModelMissing(_) => ReadFailure::NoVoice,
        other => ReadFailure::Fault(fault_of(other)),
    }
}

/// The next state for one event, and the command the executor runs for it. A clip that arrives after a Stop, or
/// after the read was replaced, produces no command: nothing is queued for the card.
pub fn next(state: &ReadState, event: ReadEvent) -> (ReadState, Option<ReadCommand>) {
    match event {
        ReadEvent::Start { text, voice } => start(state, text, &voice),
        ReadEvent::Stop => (ReadState::Idle, Some(ReadCommand::Stop)),
        ReadEvent::Synthesised(result) => synthesised(state, result),
        ReadEvent::Finished if *state == ReadState::Playing => (ReadState::Idle, None),
        ReadEvent::Finished => (state.clone(), None),
    }
}

/// A press: starts a synthesis when the voice is installed and the text is not empty, else shows the no-voice state.
fn start(state: &ReadState, text: String, voice: &ModelState) -> (ReadState, Option<ReadCommand>) {
    if *state == ReadState::Reading {
        return (ReadState::Reading, None);
    }
    if disabled_reason(voice).is_some() {
        return (ReadState::NoVoice, None);
    }
    if text.trim().is_empty() {
        return (ReadState::Idle, None);
    }
    (ReadState::Reading, Some(ReadCommand::Synthesise(text)))
}

/// A synthesis result: plays the clip only while a read is in flight, so a late result after Stop is dropped.
fn synthesised(
    state: &ReadState,
    result: Result<Clip, ReadFailure>,
) -> (ReadState, Option<ReadCommand>) {
    if *state != ReadState::Reading {
        return (state.clone(), None);
    }
    match result {
        Ok(clip) => (ReadState::Playing, Some(ReadCommand::Play(clip))),
        Err(ReadFailure::NoVoice) => (ReadState::NoVoice, None),
        Err(ReadFailure::Fault(fault)) => (ReadState::Failed(fault.english), None),
        Err(ReadFailure::Other(message)) => (ReadState::Failed(message), None),
    }
}
