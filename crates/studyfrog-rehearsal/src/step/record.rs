//! Building the run's events, and the latency of the item on screen.

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::uid::Uid;

use crate::session::Session;

/// Build the next run event, numbered from the session's sequence counter.
pub(super) fn event(s: &mut Session, t_ms: u32, item: Option<Uid>, kind: EventKind) -> RunEvent {
    let seq = s.next_seq;
    s.next_seq += 1;
    RunEvent {
        run: s.run.uid,
        seq,
        t_ms,
        item,
        kind,
    }
}

/// Time the current item has been on screen, without paused time.
pub(super) fn item_latency(s: &Session, t_ms: u32) -> u32 {
    t_ms.saturating_sub(s.shown_at_ms)
        .saturating_sub(s.paused_in_item_ms)
}
