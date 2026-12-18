//! Whether the current item of a run is answered by typing: its opt-in comparison format (STORY-0260), or the
//! run's typed sample in an answer run.

use studyfrog_core::format_compare::is_typed_format;
use studyfrog_core::run::RunMode;
use studyfrog_rehearsal::session::current_item;

use crate::run_state::RunView;

/// Tells whether the current item is answered by typing: never for notes, by the format assigned in a comparison, or by the typed sample in answer mode.
pub(super) fn is_item_typed(run: &RunView) -> bool {
    let Some((uid, content)) =
        current_item(&run.session).and_then(|uid| run.content.get(&uid).map(|c| (uid, c)))
    else {
        return false;
    };
    if content.is_note {
        return false;
    }
    // An item of an opt-in format comparison is answered in the format it was assigned (STORY-0260).
    if let Some(format) = run.session.formats.get(&uid) {
        return is_typed_format(*format);
    }
    if run.session.run.mode != RunMode::Answer {
        return false;
    }
    match run.session.run.plan.typed_sample {
        Some(pct) => {
            studyfrog_rehearsal::typed_sample::is_typed_sample(run.session.run.plan.seed, uid, pct)
        }
        None => true,
    }
}
