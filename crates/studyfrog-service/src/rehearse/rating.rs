//! Rates an item outside a run or inside one: the review and memory state for every stack that holds it.

use rusqlite::Connection;
use studyfrog_core::review::Rating;
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::stack_scope::holders_of;
use studyfrog_store::telemetry::{TelemetryPoint, record_telemetry};

use crate::rating_timing::RatingTiming;

use super::per_stack::rate_in_stack;

/// A rating outside any run (the assistant's exam): it counts in every stack that holds the item.
pub(crate) fn rate_item(
    conn: &Connection,
    item: Uid,
    given: (Rating, Option<RatingTiming>),
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<(), StoreError> {
    let stacks = holders_of(conn, item)?;
    rate_item_in(conn, (item, &stacks), (given.0, given.1, false), now, vault)
}

/// One rating, written as one review and one new memory state for every stack in `stacks`, each with that stack's
/// own scheduler, retention and history. The flag says whether the item's hint was opened for it.
pub(crate) fn rate_item_in(
    conn: &Connection,
    (item, stacks): (Uid, &[Uid]),
    given: (Rating, Option<RatingTiming>, bool),
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<(), StoreError> {
    let mut first = None;
    for stack in stacks {
        let id = rate_in_stack(conn, (item, *stack, first), given, now, vault)?;
        first = first.or(Some(id));
    }
    if let Some(t) = given.1 {
        record_telemetry(
            conn,
            &TelemetryPoint {
                item,
                reviewed_at_ms: now.0,
                latency_ms: t.latency_ms,
                dwell_ms: t.dwell_ms,
                semantic_score: t.semantic.map(|s| s.clamp(0.0, 1.0)),
                text_complexity: t.text_words,
            },
        )?;
    }
    Ok(())
}
