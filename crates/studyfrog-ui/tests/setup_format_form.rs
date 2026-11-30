#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The run setup's format choice (STORY-0259): cloze-only and match are edits of the form, and the cloze
//! choice reaches the plan the run is started with.

use studyfrog_core::run::RunMode;
use studyfrog_ui::setup::{
    Preset, SetupEdit, SetupForm, apply_edit, form_for_preset, plan_from_form,
};

#[test]
fn the_cloze_choice_reaches_the_plan_and_survives_a_preset() {
    let form = apply_edit(SetupForm::default(), SetupEdit::ClozeOnly(true));
    assert!(plan_from_form(&form, 0).unwrap().filter.cloze_only);

    let reset = apply_edit(form, SetupEdit::Preset(Preset::Shuffled));
    assert!(
        reset.cloze_only,
        "a preset keeps what to rehearse, cloze included"
    );
    assert!(plan_from_form(&reset, 0).unwrap().filter.cloze_only);

    let off = apply_edit(reset, SetupEdit::ClozeOnly(false));
    assert!(!plan_from_form(&off, 0).unwrap().filter.cloze_only);
}

#[test]
fn the_default_setup_is_unchanged_by_the_format_choice() {
    let plan = plan_from_form(&form_for_preset(Preset::Spaced, RunMode::Flip), 0).unwrap();
    assert!(
        !plan.filter.cloze_only,
        "without a choice every item is rehearsed"
    );
}

#[test]
fn match_is_a_format_of_the_setup() {
    let form = apply_edit(SetupForm::default(), SetupEdit::Mode(RunMode::Match));
    assert_eq!(form.mode, RunMode::Match);
    assert!(
        plan_from_form(&form, 0).is_ok(),
        "a match round needs no run plan checks"
    );
}
