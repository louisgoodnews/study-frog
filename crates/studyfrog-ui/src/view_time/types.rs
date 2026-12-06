use studyfrog_core::uid::Uid;
use studyfrog_core::views::ViewKind;

/// A visit to record: the item, view or edit, the active time and the reading time of its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewRecord {
    /// The item.
    pub item: Uid,
    /// View or edit.
    pub kind: ViewKind,
    /// Active milliseconds.
    pub active_ms: u32,
    /// How long the item's text should take to read, if it has words.
    pub expected_ms: Option<u32>,
}

/// The visit in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewTracker {
    /// The item on the page.
    pub uid: Uid,
    /// The clock at the last tick.
    pub last_tick: f64,
    /// The clock at the last input.
    pub last_input: f64,
    /// Active seconds so far.
    pub active: f64,
    /// The file fingerprint when the page opened; a different one means the item was saved.
    pub opened_hash: u64,
    /// The item was changed or saved during the visit.
    pub edited: bool,
    /// How long the item's text should take to read at the user's speed.
    pub expected_ms: Option<u32>,
}
