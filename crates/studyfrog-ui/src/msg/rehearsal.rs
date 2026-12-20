//! Run setup and rehearsal messages.

use std::collections::HashMap;

use crate::run_state::{ItemContent, Scored};
use crate::setup::SetupEdit;
use studyfrog_core::{format_compare::ComparedFormat, review::Rating, run::Run, uid::Uid};
use studyfrog_rehearsal::input::Action;

/// A run that was created and stored, with the format each item of an opt-in comparison is presented in
/// (STORY-0260). The formats are empty when the run compares nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct StartedRun {
    /// The run.
    pub run: Run,
    /// The presented format of each compared item.
    pub formats: HashMap<Uid, ComparedFormat>,
}

/// Run setup and rehearsal messages.
#[derive(Debug, Clone, PartialEq)]
pub enum MsgRehearsal {
    /// A field of the run setup form changed.
    Setup(SetupEdit),
    /// Another step of the run setup.
    SetupStep(crate::setup::SetupStep),
    /// The number of items a run would contain (or why that could not be counted).
    PreviewReady(Result<usize, String>),
    /// "Start rehearsal" was activated.
    StartRunClicked,
    /// The run was created and stored.
    RunReady(Result<StartedRun, String>),
    /// The user did something in the run (key press or button).
    RunAction(Action),
    /// A choice item's options were picked or submitted (STORY-0222).
    Choice(crate::run_update::choice::ChoiceMsg),
    /// The answer field changed.
    AnswerEdited(String),
    /// An item's content was loaded.
    ItemLoaded(Uid, Result<ItemContent, String>),
    /// A typed answer was compared with its reference.
    AnswerScored(Uid, Result<Scored, String>),
    /// A push-to-talk event: a press or release of the button, or the result of its recording (STORY-0324).
    Speech(studyfrog_speech::ptt_state::PttEvent),
    /// Read aloud: a press, a stop, a synthesis result or the end of playback (STORY-0272).
    ReadAloud(studyfrog_speech::read_state::ReadEvent),
    /// The first-use voice notice was acknowledged (DEC-0101 item 7).
    SpeechNoticeAcknowledged,
    /// "Apply" was activated for a suggested rating.
    ApplySuggestion {
        /// Item UID.
        item: Uid,
        /// Expected current rating.
        expected: Rating,
        /// Suggested target rating.
        to: Rating,
    },
    /// A rating was replaced (or not).
    Rerated(Uid, Result<(), String>),
    /// A step was saved (or not).
    StepRecorded(Result<(), String>),
    /// "Back to setup" after a run.
    LeaveRun,
}
