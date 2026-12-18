//! Converting the item on screen to the other format (STORY-0329). The item keeps its identity and its review
//! history; only its presentation changes. A question is answered by typing, a card by flipping.

use studyfrog_core::format_compare::ComparedFormat;
use studyfrog_core::format_fit::FitFormat;

use crate::session::{Session, current_item};

/// Present the item on screen as `to`. Does nothing when no item is on screen.
pub(super) fn convert(s: &mut Session, to: FitFormat) {
    let Some(item) = current_item(s) else {
        return;
    };
    s.fit.insert(item, to);
    let presented = match to {
        FitFormat::Card => ComparedFormat::Flip,
        FitFormat::Question => ComparedFormat::Type,
    };
    s.formats.insert(item, presented);
}
