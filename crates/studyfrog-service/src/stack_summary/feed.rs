//! The activity feed of a stack's Summary: the newest creations, edits and rehearsals of its items.

use std::collections::HashMap;

use studyfrog_core::uid::Uid;
use studyfrog_store::item_meta::ItemMeta;

/// Most entries of the activity feed.
pub const FEED: usize = 20;

/// What happened to an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Happened {
    /// It was created.
    Created,
    /// Its file was edited.
    Edited,
    /// It was rehearsed.
    Rehearsed,
}

/// One line of the feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    /// The item.
    pub uid: Uid,
    /// Its title.
    pub title: String,
    /// What happened.
    pub what: Happened,
    /// When, in Unix milliseconds.
    pub at_ms: i64,
}

/// The newest `FEED` changes among `items`, newest first; `last` holds each item's latest rehearsal time.
pub(super) fn feed(items: &[(&Uid, &ItemMeta)], last: &HashMap<Uid, i64>) -> Vec<Activity> {
    let mut all = Vec::new();
    for (uid, m) in items {
        let mut add = |what, at: Option<i64>| {
            if let Some(at_ms) = at {
                all.push(Activity {
                    uid: **uid,
                    title: m.title.clone(),
                    what,
                    at_ms,
                });
            }
        };
        add(Happened::Created, m.created_ms);
        add(
            Happened::Edited,
            m.updated_ms.filter(|u| Some(*u) != m.created_ms),
        );
        add(Happened::Rehearsed, last.get(uid).copied());
    }
    all.sort_by(|a, b| b.at_ms.cmp(&a.at_ms).then(a.uid.cmp(&b.uid)));
    all.truncate(FEED);
    all
}
