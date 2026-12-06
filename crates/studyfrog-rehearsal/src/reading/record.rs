//! Per-item record of a run: what was rated and marked, and how long the item was read.

use studyfrog_core::event::{Difficulty, EventKind, RunEvent};
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;

/// What the log says about one item in a run (the last values win when an item came back).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemRecord {
    /// The item.
    pub item: Uid,
    /// The rating given.
    pub rated: Option<Rating>,
    /// The difficulty the user marked.
    pub marked: Option<Difficulty>,
    /// Milliseconds between revealing the answer and rating it, paused time excluded.
    pub read_ms: Option<u32>,
}

/// One record per item, in order of first appearance.
pub fn item_records(events: &[RunEvent]) -> Vec<ItemRecord> {
    let mut records: Vec<ItemRecord> = Vec::new();
    let mut revealed: Option<(Uid, u32, u32)> = None; // item, t at reveal, pause total at reveal
    let (mut paused_total, mut paused_at) = (0_u32, None::<u32>);
    for e in events {
        match &e.kind {
            EventKind::RunPaused => paused_at = Some(e.t_ms),
            EventKind::RunResumed => {
                paused_total += paused_at.take().map_or(0, |at| e.t_ms.saturating_sub(at));
            }
            _ => {}
        }
        let Some(item) = e.item else { continue };
        let at = match records.iter().position(|r| r.item == item) {
            Some(i) => i,
            None => {
                records.push(ItemRecord {
                    item,
                    rated: None,
                    marked: None,
                    read_ms: None,
                });
                records.len() - 1
            }
        };
        match &e.kind {
            EventKind::ItemShown => {
                records[at] = ItemRecord {
                    item,
                    rated: None,
                    marked: None,
                    read_ms: None,
                };
            }
            EventKind::ItemMarked(d) => records[at].marked = Some(*d),
            EventKind::ItemFlipped | EventKind::AnswerSubmitted(_) => {
                revealed = Some((item, e.t_ms, paused_total));
            }
            EventKind::ItemRated(r) => {
                records[at].rated = Some(*r);
                records[at].read_ms = revealed
                    .filter(|(i, _, _)| *i == item)
                    .map(|(_, t, p)| e.t_ms.saturating_sub(t).saturating_sub(paused_total - p));
            }
            _ => {}
        }
    }
    records
}
