//! Moves the case-study setup on to its next step, once the current one is answered.

use super::CaseUi;
use super::load::options_of;

/// Moves the case-study setup to the next case, wrapping round to the first.
pub(super) fn next(cs: CaseUi) -> CaseUi {
    if cs.cases.is_empty() {
        return cs;
    }
    let current = (cs.current + 1) % cs.cases.len();
    CaseUi {
        current,
        picked: vec![false; options_of(&cs.cases, current)],
        rationale: String::new(),
        report: None,
        checked_by_model: false,
        note: None,
        pending: false,
        ..cs
    }
}
