//! Run-level control: pausing, resuming and aborting a run.

use studyfrog_core::event::EventKind;
use studyfrog_core::run::RunState;

use crate::input::StepOutput;
use crate::session::{ItemPhase, Session};

use super::record::event;

/// Pause a running run and remember when the pause began.
pub(super) fn pause(s: &mut Session, t: u32, out: &mut StepOutput) {
    s.run.state = RunState::Paused;
    s.paused_at_ms = Some(t);
    out.events.push(event(s, t, None, EventKind::RunPaused));
}

/// Resume a paused run and add the paused time to the item and run totals.
pub(super) fn resume(s: &mut Session, t: u32, out: &mut StepOutput) {
    let paused = s.paused_at_ms.take().map_or(0, |at| t.saturating_sub(at));
    s.paused_in_item_ms = s.paused_in_item_ms.saturating_add(paused);
    s.paused_total_ms = s.paused_total_ms.saturating_add(paused);
    s.run.state = RunState::Running;
    out.events.push(event(s, t, None, EventKind::RunResumed));
}

/// End the run as aborted, with no item left on screen.
pub(super) fn abort(s: &mut Session, t: u32, out: &mut StepOutput) {
    s.phase = ItemPhase::NoItem;
    s.run.state = RunState::Aborted;
    out.events.push(event(s, t, None, EventKind::RunAborted));
}
