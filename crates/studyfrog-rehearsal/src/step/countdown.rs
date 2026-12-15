//! The countdown: detecting when the active time has run out, and ending the run when it does.

use studyfrog_core::event::EventKind;
use studyfrog_core::run::RunState;

use crate::input::StepOutput;
use crate::pacing::remaining_ms;
use crate::session::{ItemPhase, Session, current_item};

use super::record::event;

/// A countdown whose active time has run out while the run was running.
pub(super) fn timed_out(s: &Session, t: u32) -> bool {
    s.run.state == RunState::Running && remaining_ms(s, t) == Some(0)
}

/// End a countdown: the item on screen is not answered (no rating, no schedule change) and the run is finished.
pub(super) fn time_up(s: &mut Session, t: u32) -> StepOutput {
    let mut out = StepOutput::default();
    let open = current_item(s);
    out.events.push(event(s, t, open, EventKind::TimeUp));
    s.phase = ItemPhase::NoItem;
    s.run.state = RunState::Finished;
    out.events.push(event(s, t, None, EventKind::RunFinished));
    out
}
