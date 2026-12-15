//! The time of an event, and the order events are replayed in.

use super::*;

/// When an event happened.
pub(super) fn at_of(e: &FamEvent) -> UnixMs {
    match e {
        FamEvent::Rating { at, .. } | FamEvent::View { at, .. } | FamEvent::Edit { at } => *at,
    }
}

/// A total order for events: by time, then by kind and size, so that events at the same instant give the same
/// result whatever order they were stored in.
pub(super) fn sort_key(e: &FamEvent) -> (i64, u8, u32, u32) {
    match *e {
        FamEvent::Edit { at } => (at.0, 0, 0, 0),
        FamEvent::Rating {
            at,
            rating,
            answer_ms,
            ..
        } => (
            at.0,
            1,
            u32::from(rating_value(rating)),
            answer_ms.unwrap_or(0),
        ),
        FamEvent::View { at, active_ms, .. } => (at.0, 2, active_ms, 0),
    }
}
