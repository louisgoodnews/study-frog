#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Settings panels span the row, not a centred 860 pt column (TASK-0331, DEC-0063).
//!
//! The test draws the Settings screen's own `draw` in a harness and reads the first panel heading of each tab. A
//! card's own width is not in the headless tree, so the check is the placement the old column broke: the heading
//! keeps its left edge as the window widens. Under the 860 pt column the edge moved with the window (centred).

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::app_settings_ui::{SettingsTab, tab_key};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;
use studyfrog_ui::view::settings;

/// The tabs checked, each with the heading of its first panel.
const TABS: [(SettingsTab, &str); 3] = [
    (SettingsTab::Study, "Scheduling"),
    (SettingsTab::Data, "Backup and restore"),
    (SettingsTab::Appearance, "Theme"),
];

/// The left edge of a tab's first panel heading in a window `width` points wide. The heading must be unique.
fn heading_left(tab: SettingsTab, heading: &str, width: f32) -> f32 {
    let mut state = State::default();
    state.app.settings_tab = Some(tab_key(tab).to_owned());
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(width, 720.0))
        .build_ui_state(
            |ui, state: &mut State| {
                // The app installs its fonts before the first frame (DEC-0082); this test draws without the app.
                studyfrog_ui::fonts::ensure(ui.ctx());
                let mut out: Vec<Msg> = Vec::new();
                settings::draw(state, ui, &mut out);
            },
            state,
        );
    h.run();
    assert_eq!(
        h.query_all_by_label(heading).count(),
        1,
        "{heading} must name one panel"
    );
    h.get_by_label(heading).rect().left()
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
