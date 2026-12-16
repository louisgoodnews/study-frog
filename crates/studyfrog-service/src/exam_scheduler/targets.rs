//! Resolving the targets of an exam plan to the unique vault items they cover.

use std::collections::HashSet;

use studyfrog_calendar::exam_plan::ExamTarget;
use studyfrog_calendar::exam_schedule::ExamSchedItem;
use studyfrog_core::time::UnixMs;
use studyfrog_store::schedule::load_mem_state;

use crate::library_rows::{LibraryItem, load_library_rows};
use crate::session::{ServiceError, VaultSession};

/// Whether a library item is covered by one of the targets: the item itself, or a stack it is in.
fn matches_targets(item: &LibraryItem, targets: &[ExamTarget]) -> bool {
    targets.iter().any(|t| match t {
        ExamTarget::Item(uid) => *uid == item.uid,
        ExamTarget::Stack(folder) => item.row.stacks.iter().any(|s| s == folder),
    })
}

/// Resolve all unique vault items attached to `targets` into `ExamSchedItem` entries.
pub fn resolve_target_items(
    session: &VaultSession,
    targets: &[ExamTarget],
    now: UnixMs,
) -> Result<Vec<ExamSchedItem>, ServiceError> {
    if targets.is_empty() {
        return Ok(Vec::new());
    }
    let rows = load_library_rows(session, now)?;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for item in rows {
        if !matches_targets(&item, targets) || !seen.insert(item.uid) {
            continue;
        }
        let stability_days = load_mem_state(&session.conn, item.uid)
            .ok()
            .flatten()
            .map_or(0.0, |m| m.state.stability);
        out.push(ExamSchedItem {
            uid: item.uid,
            is_new: item.row.reviews == 0,
            familiarity: item.row.familiarity.unwrap_or(0.0),
            stability_days,
        });
    }
    Ok(out)
}
