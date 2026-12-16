//! Opens the case-study view, takes in the cases it reads, and ticks options of the current case. Pure.

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::case_study::CaseStudyItem;

use super::{CaseUi, with_case};
use crate::effect::{Effect, EffectBrowse};
use crate::setup::stack_source::{StackSource, stack_source};
use crate::state::State;

/// Opens the view for the selected stack and asks for its cases, or says why there are none.
pub(super) fn open(state: &mut State) -> Vec<Effect> {
    let folder = match stack_source(state) {
        StackSource::Stack(f) => Some(f),
        StackSource::Inbox => None,
        StackSource::Nothing => {
            let cs = CaseUi {
                error: Some(
                    "Tick a stack in the What step, or open one in the library, then its case studies."
                        .to_owned(),
                ),
                ..CaseUi::default()
            };
            with_case(state, Some(cs));
            return Vec::new();
        }
    };
    let cs = CaseUi {
        loading: true,
        ..CaseUi::default()
    };
    with_case(state, Some(cs));
    vec![Effect::Browse(EffectBrowse::LoadCases(folder))]
}

/// Takes in the cases that were read, or the reason there are none; the first case's options are
/// unticked.
pub(super) fn loaded(cs: CaseUi, result: Result<Vec<(Uid, CaseStudyItem)>, String>) -> CaseUi {
    match result {
        Err(e) => CaseUi {
            loading: false,
            error: Some(e),
            ..cs
        },
        Ok(cases) if cases.is_empty() => CaseUi {
            loading: false,
            error: Some("This stack has no case studies yet.".to_owned()),
            ..cs
        },
        Ok(cases) => {
            let picked = vec![false; options_of(&cases, 0)];
            CaseUi {
                cases,
                loading: false,
                error: None,
                picked,
                ..cs
            }
        }
    }
}

/// The number of options of the case at `idx`, or zero when there is no such case.
pub(super) fn options_of(cases: &[(Uid, CaseStudyItem)], idx: usize) -> usize {
    cases.get(idx).map_or(0, |(_, c)| c.options.len())
}

/// Ticks or unticks option `i` of the current case. An index past the options changes nothing.
pub(super) fn pick(cs: CaseUi, i: usize, on: bool) -> CaseUi {
    let mut cs = cs;
    if let Some(slot) = cs.picked.get_mut(i) {
        *slot = on;
    }
    cs
}
