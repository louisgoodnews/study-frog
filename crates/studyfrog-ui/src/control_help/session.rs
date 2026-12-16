//! The command table rows of the session-wide requests: notices, dismissing, settling and quitting.

use crate::control_help::Row;

/// Rows for the requests that are not about one screen.
pub const ROWS: &[Row] = &[
    ("notices", "the recent notifications", "read"),
    (
        "dismiss | close",
        "Msg::DismissNotice | Modal Close, Discard (what was written in a dialog is lost)",
        "read",
    ),
    ("settle", "wait until background work is done", "read"),
    (
        "quit",
        "headless only (studyfrog app run): the run loop ends after this answer; a window refuses it",
        "write",
    ),
];
