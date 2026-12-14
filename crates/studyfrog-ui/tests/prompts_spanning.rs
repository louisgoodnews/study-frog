#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Prompts screen's panels span the row, not a centred 860 px column (TASK-0330, DEC-0063).

use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_ui::model::{apply, frame};
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

/// The old centred column of the screen (`kit::column(ui, 860.0, …)`): the search card must outgrow it.
const OLD_COLUMN: f32 = 860.0;

/// The width of the search field on the Prompts screen, measured in one headless frame of a window `width` points
/// wide. The field fills the search card, so its width follows the card's width.
fn search_width(width: f32) -> f32 {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Prompts)));
    let mut h = Harness::builder()
        .with_size(vec2(width, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    h.run();
    let field = h
        .query_all_by_role(Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() == Some("Search prompts"))
        .expect("the search field, labelled \"Search prompts\"");
    field.rect().width()
}

#[test]
fn the_search_card_spans_the_row_as_the_window_grows() {
    let narrow = search_width(1200.0);
    let wide = search_width(1600.0);
    assert!(
        wide > OLD_COLUMN,
        "at 1600 px the search card is {wide} wide (1200 px: {narrow}), still the old 860 px column"
    );
    assert!(
        (wide - narrow - 400.0).abs() < 1.0,
        "the card should grow by the 400 px the window grew: {narrow} at 1200 px, {wide} at 1600 px"
    );
}
