//! Opening the hint of the item on screen: one hint event per item step, with no effect on the rating's
//! timing. The one-step lowering is applied when the item is rated (see `rate`).

use studyfrog_core::event::EventKind;
use studyfrog_core::uid::Uid;

use crate::input::StepOutput;
use crate::session::Session;

use super::record::event;

/// Record that the hint of `item` was opened. A second opening in the same step records nothing.
pub(super) fn open_hint(s: &mut Session, t: u32, item: Option<Uid>, out: &mut StepOutput) {
    if s.hint_open {
        return;
    }
    s.hint_open = true;
    out.events.push(event(s, t, item, EventKind::HintOpened));
}
