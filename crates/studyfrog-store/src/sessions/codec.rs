//! Column encoding of a session's repeat and end rule, and the corrupt-row error.

use crate::error::StoreError;
use studyfrog_calendar::session::{Ends, Repeat};
use studyfrog_core::civil::format_date;

/// Build the error for a stored value that cannot be read back.
pub(super) fn corrupt(what: &str, v: &str) -> StoreError {
    StoreError::Corrupt(format!("{what}: {v:?}"))
}

/// Split a repeat rule into the `repeat_kind`, `repeat_every` and `repeat_days` columns.
pub(super) fn repeat_columns(r: Repeat) -> (&'static str, u16, u8) {
    match r {
        Repeat::Never => ("never", 1, 0),
        Repeat::Daily { every } => ("daily", every, 0),
        Repeat::Weekly { every, days } => ("weekly", every, days),
        Repeat::Monthly { every } => ("monthly", every, 0),
    }
}

/// Split an end rule into the `ends_kind`, `ends_date` and `ends_count` columns.
pub(super) fn ends_columns(e: Ends) -> (&'static str, Option<String>, Option<u32>) {
    match e {
        Ends::Forever => ("forever", None, None),
        Ends::On(d) => ("on", Some(format_date(d)), None),
        Ends::After(n) => ("after", None, Some(n)),
    }
}
