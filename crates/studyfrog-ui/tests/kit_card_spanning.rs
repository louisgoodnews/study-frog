#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A spanning frame is as wide as the row it is drawn in, for short and long content (TASK-0323).

use eframe::egui::{Frame, vec2};
use studyfrog_ui::view::kit_card::spanning_frame;

/// The row's width and the frame's outer width, measured in one headless frame.
fn measure(text: String) -> (f32, f32) {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(640.0, 200.0))
        .build_ui_state(
            |ui, widths: &mut (f32, f32)| {
                let row = ui.available_width();
                let framed = spanning_frame(ui, Frame::new().inner_margin(6.0), |ui| {
                    ui.label(text.as_str());
                });
                *widths = (row, framed.response.rect.width());
            },
            (0.0, 0.0),
        );
    h.run();
    *h.state()
}

#[test]
fn spanning_frame_is_as_wide_as_the_row_for_short_and_long_text() {
    for text in ["1 item in view".to_owned(), "long ".repeat(60)] {
        let (row, frame) = measure(text);
        assert!(row > 0.0, "the row has width");
        assert!(
            (frame - row).abs() < 0.5,
            "frame {frame} should equal row {row}"
        );
    }
}
