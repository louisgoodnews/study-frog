//! Regression test: prose in a measured column starts at the edge of the heading above it (Settings, 1600 px).

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// The heading above the prose.
const HEADING: &str = "Heading";
/// The prose line under test.
const BODY: &str = "Body prose that should start at the heading edge.";

/// The prose starts at the same x as the heading above it, so it is not centred on the page.
#[test]
fn prose_in_a_measured_column_starts_at_the_heading_edge() {
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1600.0, 400.0))
        .build_ui(|ui| {
            ui.label(HEADING);
            super::measured(ui, |ui| {
                ui.label(BODY);
            });
        });
    h.run();
    let heading = h.get_by_label(HEADING).rect().left();
    let body = h.get_by_label(BODY).rect().left();
    assert!(
        (heading - body).abs() < 0.5,
        "prose starts at x={body}, the heading at x={heading}"
    );
}
