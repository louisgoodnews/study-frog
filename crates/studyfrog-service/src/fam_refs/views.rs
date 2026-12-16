//! Building the references view of each item: the view of every stack that holds it, primary stack first.

use std::collections::HashMap;

use studyfrog_core::uid::Uid;
use studyfrog_store::overview::StackRow;

use super::types::{RefScore, RefView};

/// The references of each item, primary stack first.
pub fn views_by_item(scores: &[RefScore], stacks: &[StackRow]) -> HashMap<Uid, Vec<RefView>> {
    let mut out: HashMap<Uid, Vec<RefView>> = HashMap::new();
    for s in scores {
        let title = stacks
            .iter()
            .find(|st| st.uid == s.stack)
            .map_or_else(|| "Inbox".to_owned(), |st| st.title.clone());
        out.entry(s.uid).or_default().push(RefView {
            stack: s.stack,
            folder: s.folder.clone(),
            title,
            primary: s.primary,
            value: s.fam.map(|f| f.value),
            percent: s.fam.map(|f| ((f.value * 100.0).round() as u8).min(100)),
            difficulty: s.difficulty,
            stability: s.stability,
            due_ms: s.due.map(|d| d.0),
            reviews: s.reviews,
        });
    }
    out
}
