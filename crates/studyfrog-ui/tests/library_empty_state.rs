#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The items empty state fills its panel and centres its text, at 1200 and 1600 px (TASK-0324).

mod common;

use common::views::{lib_item, open_model};
use eframe::egui::{Rect, vec2};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgBrowse};
use studyfrog_ui::view::library_table;

/// The height of the panel the empty state is drawn in, as `items.rs` allocates it.
const PANEL_HEIGHT: f32 = 400.0;

/// The model, and the panel rect captured during the frame.
type Shot = (Model, Option<Rect>);

/// Draws the empty state in a panel of `PANEL_HEIGHT` and returns the panel rect and the text's rect.
fn render(model: Model, width: f32, text: &str) -> (Rect, Rect) {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(width, 900.0))
        .build_ui_state(
            |ui, (model, panel): &mut Shot| {
                let mut out: Vec<Msg> = Vec::new();
                let area = ui.allocate_ui(vec2(ui.available_width(), PANEL_HEIGHT), |ui| {
                    let reserved = ui.max_rect();
                    library_table::draw(&model.state, ui, &mut out);
                    reserved
                });
                *panel = Some(area.inner);
            },
            (model, None),
        );
    h.run_steps(3);
    let label = h.get_by_label(text).rect();
    (h.state().1.expect("the panel was drawn"), label)
}

/// Asserts the text's centre sits within 2 px of the panel's centre on both axes.
fn assert_centred(panel: Rect, label: Rect, text: &str, width: f32) {
    let d = label.center() - panel.center();
    assert!(
        d.x.abs() <= 2.0 && d.y.abs() <= 2.0,
        "{text:?} at {width} px: text centre {:?} is off the panel centre {:?}",
        label.center(),
        panel.center()
    );
    assert!(
        panel.contains(label.center()),
        "{text:?} at {width} px lies inside its panel"
    );
}

#[test]
fn an_empty_library_says_so_in_the_middle_of_the_panel() {
    for width in [1200.0, 1600.0] {
        let text = "No items here yet.";
        let (panel, label) = render(open_model(), width, text);
        assert!(
            (panel.height() - PANEL_HEIGHT).abs() < 0.5,
            "the panel fills its height"
        );
        assert_centred(panel, label, text, width);
    }
}

#[test]
fn a_search_with_no_match_says_so_in_the_middle_of_the_panel() {
    for width in [1200.0, 1600.0] {
        let text = "No items match. Clear the search?";
        let mut m = open_model();
        apply(
            &mut m,
            Msg::Library(LibraryMsg::Loaded(Ok(vec![lib_item(1, "Only item")]))),
        );
        apply(
            &mut m,
            Msg::Browse(MsgBrowse::SearchEdited("nothing like this".into())),
        );
        let (panel, label) = render(m, width, text);
        assert_centred(panel, label, text, width);
    }
}
