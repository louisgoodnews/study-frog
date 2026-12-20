//! The types of a bulk change: the edit to make, the snapshot kept for undo, and what the change did.

use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_core::status::Status;

use crate::session::VaultInfo;

/// What to do to every selected item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BulkEdit {
    /// Set the status.
    Status(Status),
    /// Set the priority.
    Priority(Priority),
    /// Set the difficulty.
    Difficulty(Difficulty),
    /// Add a tag.
    AddTag(String),
    /// Remove a tag.
    RemoveTag(String),
    /// Move to the stack with this folder.
    MoveTo(String),
    /// Add to the stack with this folder as a reference.
    AddTo(String),
    /// Move the files into the vault trash (STORY-0327).
    Delete,
}

/// The files a bulk edit touched as they were before: a vault-relative path and its text, `None` if the file did not exist.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot(pub Vec<(String, Option<String>)>);

/// What a bulk edit did.
#[derive(Debug, Clone, PartialEq)]
pub struct BulkDone {
    /// The items changed.
    pub changed: usize,
    /// The items left alone, each with the reason.
    pub skipped: Vec<String>,
    /// How to take it back.
    pub undo: Snapshot,
    /// The vault after reindexing.
    pub info: VaultInfo,
}
