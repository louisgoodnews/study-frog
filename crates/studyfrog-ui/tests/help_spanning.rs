#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Help panels span the row, and the scroll content keeps its inset (TASK-0332, DEC-0069).
//!
//! The page tree's search field fills the tree column, so its width is the column's inner width. The page editor is a
//! form outside the reading column, so its name field grows with the window. Prose stays at the reading measure.

mod common;

use common::views::open_model;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::help_types::{HelpMsg, PageEdit};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;
use studyfrog_ui::view::help;

/// A model on the Help screen, optionally with the page editor open.
fn help_model(editing: bool) -> Model {
    let mut m = open_model();
    m.state.toasts.clear();
    apply(&mut m, Msg::Help(HelpMsg::ForScreen));
    if editing {
        m.state.help.edit = Some(PageEdit {
            original: None,
            name: String::new(),
            text: String::new(),
            problem: None,
            saving: false,
        });
    }
    assert_eq!(m.state.screen, Screen::Help);
    m
}

/// The width of a labelled widget in a window `width` points wide, after one frame of the Help screen.
fn width_of(m: Model, label: &str, width: f32) -> f32 {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(eframe::egui::vec2(width, 720.0))
        .build_ui_state(
            |ui, state: &mut studyfrog_ui::state::State| {
                // The app installs its fonts before the first frame (DEC-0082); this test draws without the app.
                studyfrog_ui::fonts::ensure(ui.ctx());
                let mut out: Vec<Msg> = Vec::new();
                help::draw(state, ui, &mut out);
            },
            m.state,
        );
    egui_extras::install_image_loaders(&h.ctx);
    h.run();
    h.get_by_role_and_label(eframe::egui::accesskit::Role::TextInput, label)
        .rect()
        .width()
}

#[test]
fn the_tree_search_field_has_the_same_width_as_the_window_widens() {
    let narrow = width_of(help_model(false), "Search help", 1200.0);
    let wide = width_of(help_model(false), "Search help", 1600.0);
    assert!(
        (wide - narrow).abs() < 1.0,
        "the tree column is fixed: {narrow} at 1200 px, {wide} at 1600 px"
    );
}

#[test]
fn the_page_editor_spans_the_row_as_the_window_widens() {
    let label = "Page name";
    let narrow = width_of(help_model(true), label, 1200.0);
    let wide = width_of(help_model(true), label, 1600.0);
    assert!(
        wide - narrow > 300.0,
        "the editor's field should grow with the window: {narrow} at 1200 px, {wide} at 1600 px"
    );
}
