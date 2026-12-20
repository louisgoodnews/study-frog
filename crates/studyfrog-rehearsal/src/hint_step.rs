//! Whether the hint was opened in the step of an item's rating (STORY-0326). A hint opened in an earlier step of a
//! requeued item does not lower the rating given in a later step (DEC-0056), so the review must not show it.

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::uid::Uid;

/// True when the hint of `item` was opened in the step of its last rating: after the last `ItemShown` of the item
/// before that rating, and before the rating itself. False when the item was never rated.
pub fn rated_step_hinted(events: &[RunEvent], item: Uid) -> bool {
    let of_item = |e: &RunEvent| e.item == Some(item);
    let Some(rated) = events
        .iter()
        .rposition(|e| of_item(e) && matches!(e.kind, EventKind::ItemRated(_)))
    else {
        return false;
    };
    let shown = events[..rated]
        .iter()
        .rposition(|e| of_item(e) && e.kind == EventKind::ItemShown)
        .unwrap_or(0);
    events[shown..rated]
        .iter()
        .any(|e| of_item(e) && e.kind == EventKind::HintOpened)
}
