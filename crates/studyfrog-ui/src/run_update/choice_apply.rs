//! Choice messages applied to the rehearsal run in place: the selection changes, or a submit is graded and sent
//! on through the engine's typed-answer path. Each arm changes the state and returns its effects.
use studyfrog_core::uid::Uid;
use studyfrog_md::choice::{ChoiceBlock, correct_indices, is_multiple};
use studyfrog_rehearsal::choice_grade::{ChoiceKey, grade_choice};
use studyfrog_rehearsal::input::Action;

use super::awaiting_reveal;
use super::choice::{ChoiceMsg, pending_block};
use super::engine::act_in_place;
use crate::effect::{Effect, EffectRehearsal};
use crate::model::ui_language::{label, label_args};
use crate::run_state::AnswerEffect;
use crate::run_state::choice::{
    ChoiceSelection, can_submit, chosen_count, from_indices, pick, picked_for,
};
use crate::state::State;

/// Apply one choice message to the state in place and return its effects.
pub(crate) fn apply(state: &mut State, msg: ChoiceMsg) -> Vec<Effect> {
    let Some(run) = state.rehearse.run.as_ref() else {
        return Vec::new();
    };
    let (uid, block) = match pending_block(run) {
        Some((uid, block)) => (uid, block.clone()),
        None => return reject(&label(&state.lang, "ui-misc-choice-no-item")),
    };
    if !awaiting_reveal(run) {
        return reject(&label(&state.lang, "ui-misc-choice-already-answered"));
    }
    let multiple = is_multiple(&block);
    let len = block.options.len();
    let current = picked_for(&run.choice, uid, len);
    let kind = if multiple { "multiple" } else { "single" };
    match msg {
        ChoiceMsg::Pick(n) if n < len => {
            let next = pick(&current, n, multiple);
            log_option(&next, kind);
            store(state, uid, next, len);
            Vec::new()
        }
        ChoiceMsg::Set(indices) => {
            let Some(next) = from_indices(len, &indices).filter(|_| multiple || indices.len() <= 1)
            else {
                return reject(&label(&state.lang, "ui-misc-choice-bad-options"));
            };
            store(state, uid, next, len);
            Vec::new()
        }
        ChoiceMsg::Submit => submit(state, uid, &block, &current),
        ChoiceMsg::Pick(n) => {
            let num = (n + 1).to_string();
            reject(&label_args(
                &state.lang,
                "ui-misc-choice-bad-option-num",
                &[("number", &num)],
            ))
        }
    }
}

/// Logs why a choice message was ignored and returns no effects. Keeping the log call here keeps `apply` and
/// `submit` below clippy's complexity limit.
fn reject(why: &str) -> Vec<Effect> {
    studyfrog_logging::warn!("{why}");
    Vec::new()
}

/// Grade the selection and send it through the typed-answer path; the service then records it.
fn submit(state: &mut State, uid: Uid, block: &ChoiceBlock, picked: &[bool]) -> Vec<Effect> {
    if !can_submit(picked) {
        return reject(&label(&state.lang, "ui-misc-choice-nothing-chosen"));
    }
    let key = ChoiceKey {
        options: block.options.iter().map(|o| o.text.clone()).collect(),
        correct_indices: correct_indices(block),
    };
    let Some(grade) = grade_choice(&key, picked) else {
        return Vec::new();
    };
    let mode = if grade.multiple { "multiple" } else { "single" };
    studyfrog_debugging::count("choice.submit");
    studyfrog_debugging::dump("choice", "submitted selection", &picked);
    studyfrog_logging::info!(
        chosen = %chosen_count(picked),
        mode = %mode,
        "choice answer submitted",
    );
    let run = state.rehearse.run.as_ref().map(|r| r.session.run.uid);
    let scheme = state.app.choice_grading;
    let mut effects = act_in_place(state, Action::SubmitAnswer(grade.given));
    // The engine's text comparison is not the choice verdict: the service grades the picks instead.
    effects.retain(|e| !matches!(e, Effect::Answer(AnswerEffect::Score { .. })));
    let accepted = effects
        .iter()
        .any(|e| matches!(e, Effect::Rehearsal(EffectRehearsal::RecordStep { .. })));
    if let (Some(run), true) = (run, accepted) {
        effects.push(Effect::Answer(AnswerEffect::Choice {
            run,
            item: uid,
            picked: picked.to_vec(),
            scheme,
        }));
    }
    effects
}

/// Logs one option chosen, with how many are chosen now.
fn log_option(next: &[bool], kind: &str) {
    studyfrog_logging::info!(chosen = %chosen_count(next), mode = %kind, "option chosen");
}

/// Keep the selection of `item`; its flags must match the item's `len` options.
fn store(state: &mut State, item: Uid, picked: Vec<bool>, len: usize) {
    studyfrog_debugging::check(
        "choice",
        picked.len() == len,
        "the selection has one flag per option",
    );
    studyfrog_debugging::dump("choice", "selection", &picked);
    if let Some(run) = &mut state.rehearse.run {
        run.choice = ChoiceSelection {
            item: Some(item),
            picked,
        };
    }
}
