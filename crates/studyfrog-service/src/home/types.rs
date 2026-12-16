//! The types of the home screen: a stack's waiting items, a coming calendar entry, a session of today and the summary.

use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::Date;
use studyfrog_core::uid::Uid;
use studyfrog_store::home::RunRow;
use studyfrog_store::overview::ItemRow;

/// How much of one stack is waiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackDue {
    /// The stack.
    pub uid: Uid,
    /// Its folder.
    pub folder: String,
    /// Its title.
    pub title: String,
    /// Items scheduled and due now.
    pub due: usize,
    /// Items never reviewed.
    pub new: usize,
}

/// A calendar entry in the coming days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upcoming {
    /// Title.
    pub title: String,
    /// What kind of entry.
    pub kind: EventKind,
    /// Local date.
    pub date: Date,
    /// Local start, minutes since midnight.
    pub start_minute: u16,
}

/// How many days ahead the home page looks.
pub const UPCOMING_DAYS: i64 = 7;

/// A study session happening today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodaySession {
    /// Its title.
    pub title: String,
    /// Local start, minutes since midnight.
    pub start_minute: u16,
    /// Length in minutes.
    pub duration_min: u16,
    /// The title of its stack, if it has one.
    pub stack: Option<String>,
}

/// Everything the home screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeSummary {
    /// The moment it was computed, in Unix milliseconds (for "2 days ago").
    pub now_ms: i64,
    /// The local date.
    pub today: Date,
    /// Local hour of the day, 0 to 23 (for the greeting).
    pub hour: u8,
    /// Items in today's spaced run: what is due plus the new ones the daily limits allow.
    pub ready_today: usize,
    /// Items scheduled and due now.
    pub due_now: usize,
    /// Items never reviewed.
    pub new_items: usize,
    /// Reviews recorded today.
    pub reviews_today: u32,
    /// Consecutive days with a review.
    pub streak_days: u32,
    /// Per stack, in stack order.
    pub stacks: Vec<StackDue>,
    /// The items edited most recently.
    pub recent_items: Vec<ItemRow>,
    /// The runs started most recently.
    pub recent_runs: Vec<RunRow>,
    /// Sessions planned for today, in time order.
    pub sessions_today: Vec<TodaySession>,
    /// The items that are due now, the most overdue first.
    pub due_items: Vec<ItemRow>,
    /// Calendar entries of the next days (not today).
    pub upcoming: Vec<Upcoming>,
    /// The items the user knows least, with the reasons.
    pub attention: Vec<crate::attention::Attention>,
}
