#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Settings panels span the row, not a centred 860 pt column (TASK-0331, DEC-0063).
//!
//! A card's own width is not in the headless tree (frames have no node), so the test checks the placement the old
//! column broke: the first panel heading of each tab keeps its left edge as the window widens. Under the 860 pt
//! column that edge moved with the window (centred); with the spanning frame it stays at the row's edge.

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::app_settings_ui::{SettingsTab, tab_key};
use studyfrog_ui::model::frame;
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

/// The tabs checked, each with the heading of its first panel.
const TABS: [(SettingsTab, &str); 3] = [
    (SettingsTab::Study, "Scheduling"),
    (SettingsTab::Data, "Backup and restore"),
    (SettingsTab::Appearance, "Theme"),
];

/// The left edge of a tab's first panel heading in a window `width` points wide.
fn heading_left(tab: SettingsTab, heading: &str, width: f32) -> f32 {
    let mut m = open_model();
    m.state.screen = Screen::Settings;
    m.state.app.settings_tab = Some(tab_key(tab).to_owned());
    let mut h = Harness::builder()
        .with_size(vec2(width, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    h.run();
    h.query_all_by_label(heading)
        .next()
        .expect(heading)
        .rect()
        .left()
}

#[test]
fn each_tabs_first_panel_keeps_its_place_as_the_window_widens() {
    for (tab, heading) in TABS {
        let narrow = heading_left(tab, heading, 1200.0);
        let wide = heading_left(tab, heading, 1600.0);
        assert!(
            (wide - narrow).abs() < 1.0,
            "{heading}: starts at {narrow} at 1200 px but at {wide} at 1600 px, so it is still centred"
        );
    }
}
