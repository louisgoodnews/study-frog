//! The types of the references view: what one stack makes of one item, scored and as the item page shows it.

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::familiarity::{FamContext, FamEvent, Familiarity};

/// What one stack makes of an item.
#[derive(Debug, Clone, PartialEq)]
pub struct RefScore {
    /// The item.
    pub uid: Uid,
    /// The stack (`Uid(0)` for the Inbox).
    pub stack: Uid,
    /// The stack's folder, `None` for the Inbox.
    pub folder: Option<String>,
    /// Whether this is the item's primary stack (its folder) rather than a reference.
    pub primary: bool,
    /// What the history of this stack says, `None` without one.
    pub fam: Option<Familiarity>,
    /// The history behind it, for explaining the value.
    pub events: Vec<FamEvent>,
    /// What the value depends on besides the history.
    pub ctx: FamContext,
    /// The FSRS difficulty of the item in this stack, if it has FSRS state there.
    pub difficulty: Option<f32>,
    /// The FSRS stability of the item in this stack (its schedule in days).
    pub stability: Option<f32>,
    /// When the item is next due in this stack.
    pub due: Option<UnixMs>,
    /// How many reviews this stack has of it.
    pub reviews: u32,
}

/// What one stack makes of an item, for the item page and the library's tooltip.
#[derive(Debug, Clone, PartialEq)]
pub struct RefView {
    /// The stack (`Uid(0)` for the Inbox).
    pub stack: Uid,
    /// The stack's folder, `None` for the Inbox.
    pub folder: Option<String>,
    /// The stack's title, "Inbox" for loose items.
    pub title: String,
    /// The source: the item's own stack (`true`) or a stack that references it.
    pub primary: bool,
    /// Familiarity from 0 to 1, `None` without a history in this stack.
    pub value: Option<f32>,
    /// The same in percent.
    pub percent: Option<u8>,
    /// The FSRS difficulty in this stack.
    pub difficulty: Option<f32>,
    /// The FSRS stability in this stack (schedule in days).
    pub stability: Option<f32>,
    /// When it is next due in this stack, in milliseconds.
    pub due_ms: Option<i64>,
    /// How many reviews this stack has of it.
    pub reviews: u32,
}
