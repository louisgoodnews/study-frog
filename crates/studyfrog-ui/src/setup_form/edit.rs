//! Applying one edit to the run setup form, and the list toggling that the kind, stack and tag edits use.

use super::plan::form_for_preset;
use super::types::{SetupEdit, SetupForm};

/// Put `item` into `list` when `on`, or take it out when not; it appears at most once.
fn toggle<T: PartialEq>(mut list: Vec<T>, item: T, on: bool) -> Vec<T> {
    list.retain(|x| *x != item);
    if on {
        list.push(item);
    }
    list
}

/// Apply one edit to the form.
pub fn apply_edit(f: SetupForm, edit: SetupEdit) -> SetupForm {
    match edit {
        // A preset sets how to rehearse; what to rehearse was chosen before and stays.
        SetupEdit::Preset(p) => SetupForm {
            stacks: f.stacks.clone(),
            kinds: f.kinds.clone(),
            tags: f.tags.clone(),
            cloze_only: f.cloze_only,
            ..form_for_preset(p, f.mode)
        },
        SetupEdit::Mode(mode) => SetupForm { mode, ..f },
        SetupEdit::Order(order) => SetupForm { order, ..f },
        SetupEdit::Effect(effect) => SetupForm { effect, ..f },
        SetupEdit::Requeue(requeue_again) => SetupForm { requeue_again, ..f },
        SetupEdit::Shuffle(shuffle) => SetupForm { shuffle, ..f },
        SetupEdit::Limit(limit) => SetupForm { limit, ..f },
        SetupEdit::Kind(kind, on) => SetupForm {
            kinds: toggle(f.kinds.clone(), kind, on),
            ..f
        },
        SetupEdit::Stack(uid, on) => SetupForm {
            stacks: toggle(f.stacks.clone(), uid, on),
            ..f
        },
        SetupEdit::Stacks(uids, on) => SetupForm {
            stacks: uids
                .into_iter()
                .fold(f.stacks.clone(), |l, u| toggle(l, u, on)),
            ..f
        },
        SetupEdit::Tags(tags) => SetupForm { tags, ..f },
        SetupEdit::State(state) => SetupForm { state, ..f },
        SetupEdit::DifficultyOn(difficulty_on) => SetupForm { difficulty_on, ..f },
        SetupEdit::DiffMin(diff_min) => SetupForm { diff_min, ..f },
        SetupEdit::DiffMax(diff_max) => SetupForm { diff_max, ..f },
        SetupEdit::FamOn(fam_on) => SetupForm { fam_on, ..f },
        SetupEdit::FamBelow(fam_below) => SetupForm { fam_below, ..f },
        SetupEdit::Pacing(e) => SetupForm {
            pacing: crate::setup_pacing::edited(f.pacing.clone(), e),
            ..f
        },
        SetupEdit::TypedSample(typed_sample) => SetupForm { typed_sample, ..f },
        SetupEdit::ClozeOnly(cloze_only) => SetupForm { cloze_only, ..f },
    }
}
