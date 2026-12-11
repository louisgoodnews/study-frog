#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The settings cards span the row, not a centred 860 pt column (TASK-0331).

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::app_settings_ui::{SettingsTab, tab_label};
use studyfrog_ui::model::frame;
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

/// The left edges of the tab button (the row's edge), the group heading and the first control in its card, measured
/// in one headless frame of the Study tab in a window `width` points wide.
fn left_edges(width: f32) -> (f32, f32, f32) {
    let mut m = open_model();
    m.state.screen = Screen::Settings;
    m.state.app.settings_tab = None;
    let mut h = Harness::builder()
        .with_size(vec2(width, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    h.run();
    let row = h.get_by_label(tab_label(SettingsTab::Study)).rect().left();
    let heading = h.get_by_label("Familiarity").rect().left();
    let control = h
        .get_by_label("Record how long I look at items")
        .rect()
        .left();
    (row, heading, control)
}

#[test]
fn settings_cards_start_at_the_row_edge_at_wide_widths() {
    let mut offsets = Vec::new();
    for width in [1200.0, 1600.0] {
        let (row, heading, control) = left_edges(width);
        assert!(
            (heading - row).abs() < 1.0,
            "at {width} px the group starts at {heading}, not at the row's edge {row}"
        );
        let inset = control - heading;
        assert!(
            (0.0..40.0).contains(&inset),
            "at {width} px the card's first control is {inset} px in, not at the card's padding"
        );
        offsets.push(inset);
    }
    assert!(
        (offsets[0] - offsets[1]).abs() < 1.0,
        "the card moves with the window: {offsets:?}"
    );
}
