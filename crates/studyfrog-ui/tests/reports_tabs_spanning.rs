#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The reports tabs' content frame is as wide as the row, wider than the old 780 px reading column (TASK-0328).

use eframe::egui::{Frame, ScrollArea, vec2};
use studyfrog_ui::view::kit_card::spanning_frame;

/// The old centred reading column of the report tabs (`kit::READING_WIDTH`), which left empty borders.
const READING_WIDTH: f32 = 780.0;

/// The row's width and a tab's content frame width, measured in one headless frame of a wide window. The frame sits
/// in a vertical scroll area, as each report tab does.
fn measure(window: f32) -> (f32, f32) {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(window, 400.0))
        .build_ui_state(
            |ui, widths: &mut (f32, f32)| {
                ScrollArea::vertical().show(ui, |ui| {
                    let row = ui.available_width();
                    let framed = spanning_frame(ui, Frame::new(), |ui| {
                        ui.label("Retention");
                    });
                    *widths = (row, framed.response.rect.width());
                });
            },
            (0.0, 0.0),
        );
    h.run();
    *h.state()
}

#[test]
fn report_tab_content_is_as_wide_as_the_row_beyond_the_reading_column() {
    for window in [1200.0, 1600.0] {
        let (row, frame) = measure(window);
        assert!(
            row > READING_WIDTH,
            "the row {row} is wider than the reading column"
        );
        assert!(
            (frame - row).abs() < 0.5,
            "tab content {frame} should equal row {row}"
        );
    }
}
