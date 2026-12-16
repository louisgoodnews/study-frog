//! The scored items of the report: one entry per item and stack, and the membership tests that group them.

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::familiarity::Familiarity;
use studyfrog_store::error::StoreError;
use studyfrog_store::item_meta::load_item_meta;
use studyfrog_store::overview::{StackRow, load_indexed_items};

use super::explain::drivers;
use crate::fam_refs::reference_scores;

/// One scored item of the report: its familiarity in one stack, and the inputs behind it.
pub(crate) struct Scored {
    pub(crate) uid: Uid,
    pub(crate) title: String,
    pub(crate) folder: Option<String>,
    pub(crate) also_in: Vec<String>,
    pub(crate) priority: studyfrog_core::priority::Priority,
    pub(crate) fam: Option<Familiarity>,
    pub(crate) why: String,
}

/// One entry for every (item, stack): the stack's own value of the item. `also_in` is empty, the stack is `folder`.
pub(crate) fn score_all(
    conn: &rusqlite::Connection,
    _stacks: &[StackRow],
    now: UnixMs,
) -> Result<Vec<Scored>, StoreError> {
    let meta = load_item_meta(conn)?;
    let priority: std::collections::HashMap<Uid, _> = load_indexed_items(conn)?
        .into_iter()
        .map(|i| (i.uid, i.priority))
        .collect();
    let mut out = Vec::new();
    for s in reference_scores(conn, now)? {
        let (Some(m), Some(priority)) = (meta.get(&s.uid), priority.get(&s.uid)) else {
            continue;
        };
        out.push(Scored {
            uid: s.uid,
            title: m.title.clone(),
            folder: s.folder,
            also_in: Vec::new(),
            priority: *priority,
            fam: s.fam,
            why: drivers(&s.events, &s.ctx, now),
        });
    }
    Ok(out)
}

/// Whether the scored item belongs to the stack at `stack` or inside it, through its folder or a reference.
pub(crate) fn in_scored(s: &Scored, stack: &str) -> bool {
    let below = |f: &str| f == stack || f.starts_with(&format!("{stack}/"));
    s.folder.as_deref().is_some_and(below) || s.also_in.iter().any(|f| below(f))
}
