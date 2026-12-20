//! The trash commands of the control protocol (STORY-0327), as plain data.

/// What `trash ...` asks for. An entry is named by the id the list gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrashCmd {
    /// The trashed deletions as the app last read them.
    List,
    /// Put back the entry with this id.
    Restore(String),
    /// Delete the entry with this id for good.
    DeleteForever(String),
    /// Delete every entry in the trash for good.
    Empty,
}
