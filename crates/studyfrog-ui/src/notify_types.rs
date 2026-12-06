//! The types of the notification center and how they are stored.

use studyfrog_core::uid::Uid;

use crate::state::{NoticeKind, Screen};

mod stored;
pub use stored::{from_stored, target_text, to_stored};

/// Most notifications kept; the oldest go first.
pub const MAX_NOTIFICATIONS: usize = 200;
/// Notifications older than this many milliseconds (30 days) are dropped.
pub const MAX_AGE_MS: i64 = 30 * 86_400_000;

/// What a click on a notification opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyTarget {
    /// A screen.
    Screen(Screen),
    /// An item's page.
    Item(Uid),
}

/// A notification.
#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    /// Identity within the vault.
    pub id: u64,
    /// Information or an error.
    pub kind: NoticeKind,
    /// The message.
    pub text: String,
    /// When it was raised, in Unix milliseconds.
    pub at_ms: i64,
    /// The user has dealt with it.
    pub read: bool,
    /// What a click opens.
    pub target: Option<NotifyTarget>,
}

/// Which notifications the panel lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotifyFilter {
    /// All.
    #[default]
    All,
    /// Not yet read.
    Unread,
    /// Errors only.
    Errors,
}

/// What the user can do in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyMsg {
    /// Mark one read or unread.
    MarkRead(u64, bool),
    /// Mark every one read or unread.
    MarkAll(bool),
    /// Delete one.
    Delete(u64),
    /// Delete all.
    Clear,
    /// Choose what is listed.
    Filter(NotifyFilter),
    /// Open the notification's target and mark it read.
    Open(u64),
}

/// What must be stored or asked of the database.
#[derive(Debug, Clone, PartialEq)]
pub enum NotifyEffect {
    /// Read the stored list.
    Load,
    /// Store a notification.
    Add(Notification),
    /// Mark one read or unread.
    SetRead(u64, bool),
    /// Mark all read or unread.
    SetAllRead(bool),
    /// Delete one.
    Delete(u64),
    /// Delete all.
    Clear,
    /// Drop the oldest beyond the caps.
    Prune,
    /// Write a notice to the application log: its severity, its text and when it was raised (Unix
    /// milliseconds). Works without a vault.
    Log(crate::state::NoticeKind, String, i64),
    /// Show the application's logs folder in the system's file manager. Works without a vault.
    OpenLogs,
}
