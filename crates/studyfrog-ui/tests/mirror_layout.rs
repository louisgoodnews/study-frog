#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The layout mirrors for a right-to-left language (DEC-0086): the sidebar moves to the right, and the English
//! entries of the shell keep their text. The window is 1000 points wide, so the side is read from the centre.

mod common;

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::model::Model;

/// The sidebar entry checked: its label is not in the catalogue yet, so it reads the same in every language.
const ENTRY: &str = "Achievements";

/// The centre of the widget's rectangle along x, with the vault open and the language set.
fn x_of(label: &str, language: Option<&str>) -> f32 {
    let mut m: Model = open_model();
    m.state.app.language = language.map(str::to_owned);
    let mut h = harness(m);
    h.run();
    h.run();
    h.get_by_label(label).rect().center().x
}

/// The label of the help button of the top bar, from the catalogue key the button uses, in the language given.
fn help_label(language: &str) -> String {
    let catalogue = studyfrog_i18n::load_embedded(language).unwrap();
    studyfrog_i18n::t(&catalogue, "shell-help-hint").into_owned()
}

#[test]
fn the_sidebar_is_on_the_left_in_english() {
    assert!(x_of(ENTRY, Some("en")) < 500.0);
}

#[test]
fn the_sidebar_is_on_the_right_in_arabic() {
    assert!(x_of(ENTRY, Some("ar")) > 500.0);
}

#[test]
fn the_top_bar_controls_move_to_the_left_in_arabic() {
    assert!(x_of(&help_label("en"), Some("en")) > 500.0);
    assert!(x_of(&help_label("ar"), Some("ar")) < 500.0);
}
