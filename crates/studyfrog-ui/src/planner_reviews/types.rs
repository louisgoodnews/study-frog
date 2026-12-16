//! The planned reviews' types: the date field's form, the effects and the messages.

use studyfrog_calendar::review_plan::PlanEntry;
use studyfrog_core::uid::Uid;
use studyfrog_service::review_plan::{Moved, Prior};

/// The entry being moved with the date field of the side panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveForm {
    /// The stack of the entry (`None` for the inbox).
    pub stack: Option<Uid>,
    /// The day it is on now.
    pub day: i64,
    /// The date typed or picked.
    pub text: String,
}

/// What the worker is asked to do with the planned reviews.
#[derive(Debug, Clone, PartialEq)]
pub enum ReviewEffect {
    /// Read the plan between two local days (counted from 1970-01-01).
    Load(i64, i64),
    /// Make these items due on a local day in a stack (`None`: the Inbox).
    Move(Option<Uid>, Vec<Uid>, i64),
    /// Put the due dates of a move back.
    Undo(Vec<Prior>),
}

/// What happened to the planned reviews.
#[derive(Debug, Clone, PartialEq)]
pub enum ReviewMsg {
    /// The planned reviews were read.
    Loaded(Result<Vec<PlanEntry>, String>),
    /// Open the date field for an entry.
    OpenMove(Option<Uid>, i64),
    /// The date field was edited.
    MoveText(String),
    /// Move the entry to the typed date.
    Confirm,
    /// Close the date field.
    Cancel,
    /// An entry was dropped on another day.
    Drop {
        /// The stack of the entry.
        stack: Option<Uid>,
        /// The day it was on.
        from: i64,
        /// The day it was dropped on.
        to: i64,
    },
    /// The items were moved.
    Moved(Result<Box<Moved>, String>),
    /// Take the last move back.
    Undo,
    /// The last move was taken back.
    Undone(Result<(), String>),
    /// Open the stack of an entry in the library.
    OpenStack(Option<Uid>),
    /// Show or hide the planned reviews.
    Show(bool),
}
