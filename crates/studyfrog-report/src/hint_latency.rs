//! Time until the hint was opened (STORY-0326 criterion 13): from showing an item to opening its hint, paused time
//! excluded, as the answer latency of `latency` is. Pure; reads the run event log.

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::uid::Uid;

/// Time from showing an item to opening its hint, for an item whose hint was opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HintSample {
    /// The item.
    pub item: Uid,
    /// Milliseconds, paused time excluded.
    pub ms: u32,
}

/// The item on screen and its clock at the moment it was shown.
#[derive(Clone, Copy)]
struct Shown {
    item: Uid,
    t_ms: u32,
    paused_total: u32,
}

/// Hint-opening samples from event logs (grouped by run, in order). The engine records one hint event per step, so
/// each step gives at most one sample.
pub fn hint_samples(events: &[RunEvent]) -> Vec<HintSample> {
    let mut out = Vec::new();
    let mut run = None;
    let (mut paused_total, mut paused_at) = (0_u32, None::<u32>);
    let mut shown: Option<Shown> = None;
    for e in events {
        if run != Some(e.run) {
            (run, paused_total, paused_at, shown) = (Some(e.run), 0, None, None);
        }
        match &e.kind {
            EventKind::RunPaused => paused_at = Some(e.t_ms),
            EventKind::RunResumed => {
                paused_total += paused_at.take().map_or(0, |at| e.t_ms.saturating_sub(at));
            }
            EventKind::ItemShown => {
                shown = e.item.map(|item| Shown {
                    item,
                    t_ms: e.t_ms,
                    paused_total,
                });
            }
            EventKind::HintOpened => {
                let same = shown.filter(|s| Some(s.item) == e.item);
                if let Some(s) = same {
                    let paused = paused_total.saturating_sub(s.paused_total);
                    let ms = e.t_ms.saturating_sub(s.t_ms).saturating_sub(paused);
                    out.push(HintSample { item: s.item, ms });
                }
            }
            _ => {}
        }
    }
    out
}
