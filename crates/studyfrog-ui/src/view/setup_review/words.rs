//! The words of the summary card of the run setup: each choice as a sentence fragment, in the language in use.
use studyfrog_core::plan::{Order, ScheduleEffect, StateFilter};
use studyfrog_core::run::RunMode;

use crate::model::ui_language::{label, label_args};
use crate::setup::SetupForm;
use crate::state::State;

/// The key of the words for an order.
fn order_key(o: Order) -> &'static str {
    match o {
        Order::Due => "setup-review-order-due",
        Order::Sequential => "setup-review-order-sequential",
        Order::HardestFirst => "setup-review-order-hardest",
        Order::EasiestFirst => "setup-review-order-easiest",
        Order::StalestFirst => "setup-review-order-stalest",
        Order::LowestRetrievability => "setup-review-order-lowest-retrievability",
        Order::LeastFamiliar => "setup-review-order-least-familiar",
    }
}

/// The key of the words for a state filter.
fn state_key(s: StateFilter) -> &'static str {
    match s {
        StateFilter::Any => "setup-review-state-any",
        StateFilter::New => "setup-review-state-new",
        StateFilter::Learned => "setup-review-state-learned",
        StateFilter::Due => "setup-review-state-due",
        StateFilter::NotDue => "setup-review-state-not-due",
    }
}

/// The stacks ticked, the kinds and the state, in one line.
pub(super) fn what_line(state: &State, form: &SetupForm) -> String {
    let lang = &state.lang;
    let stacks = state.vault.as_ref().map_or(Vec::new(), |v| {
        v.overview
            .stacks
            .iter()
            .filter(|s| form.stacks.contains(&s.uid))
            .map(|s| s.title.clone())
            .collect()
    });
    let from = if stacks.is_empty() {
        label(lang, "setup-review-all-stacks").into_owned()
    } else {
        stacks.join(", ")
    };
    let kinds = if form.kinds.is_empty() {
        label(lang, "setup-review-all-kinds").into_owned()
    } else {
        let count = form.kinds.len().to_string();
        label_args(lang, "setup-review-kinds-count", &[("count", &count)])
    };
    let state_text = label(lang, state_key(form.state)).into_owned();
    label_args(
        lang,
        "setup-review-what-line",
        &[("stacks", &from), ("kinds", &kinds), ("state", &state_text)],
    )
}

/// The format, the cloze and shuffle choices, the order and the limit, in one line.
pub(super) fn how_line(state: &State, form: &SetupForm) -> String {
    let lang = &state.lang;
    if form.mode == RunMode::Match {
        return label(lang, "setup-review-match-round-practice").into_owned();
    }
    let mode = match form.mode {
        RunMode::Flip => "setup-review-mode-flip",
        RunMode::Answer => "setup-review-mode-answer",
        RunMode::Exam => "setup-review-mode-exam",
        RunMode::Match => "setup-review-mode-match",
    };
    let mode = label(lang, mode).into_owned();
    let cloze = optional(state, form.cloze_only, "setup-review-cloze-only");
    let shuffle = optional(state, form.shuffle, "setup-review-shuffled");
    let limit = if form.limit.trim().is_empty() {
        label(lang, "setup-review-no-limit").into_owned()
    } else {
        label_args(
            lang,
            "setup-review-limit-at-most",
            &[("limit", form.limit.trim())],
        )
    };
    let order = label(lang, order_key(form.order)).into_owned();
    label_args(
        lang,
        "setup-review-how-line",
        &[
            ("mode", &mode),
            ("cloze", &cloze),
            ("order", &order),
            ("shuffle", &shuffle),
            ("limit", &limit),
        ],
    )
}

/// The words of a choice when it is on, else nothing.
fn optional(state: &State, on: bool, key: &str) -> String {
    if on {
        label(&state.lang, key).into_owned()
    } else {
        String::new()
    }
}

/// What the ratings do to the review schedule.
pub(super) fn effect_line(state: &State, form: &SetupForm) -> String {
    let key = match (form.mode, form.effect) {
        (RunMode::Exam, _) => "setup-exam-schedule",
        (_, ScheduleEffect::UpdateSchedule) => "setup-review-effect-update",
        (_, ScheduleEffect::PracticeOnly) => "setup-review-effect-practice",
    };
    label(&state.lang, key).into_owned()
}
