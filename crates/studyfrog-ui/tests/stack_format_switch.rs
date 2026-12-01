#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The format-comparison switch on a deck's stack page (STORY-0260): off by default, and the menu asks for the change.
use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::effect::{Effect, EffectVault};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgBrowse};
use studyfrog_ui::state::Selection;

mod common;

fn open_french() -> Model {
    let mut m = open_model();
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    m
}

#[test]
fn the_format_comparison_switch_is_off_by_default_and_asks_for_the_change() {
    let mut h = harness(open_french());
    h.run_steps(4);
    h.get_by_label("More actions").click();
    h.run_steps(4);
    h.get_by_label("Format comparison: off").click();
    h.run_steps(4);
    assert!(
        h.state().1.iter().any(|e| matches!(
            e,
            Effect::Vault(EffectVault::SetFormatComparison(f, true)) if f == "french"
        )),
        "{:?}",
        h.state().1
    );
}
