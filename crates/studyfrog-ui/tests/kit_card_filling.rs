#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A filling frame is as tall as the space left in its column, for short and long content (TASK-0326).

use eframe::egui::{Frame, vec2};
use studyfrog_ui::view::kit_card::filling_frame;

/// The column's available height and the frame's outer height, measured in one headless frame.
fn measure(text: String) -> (f32, f32) {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(640.0, 480.0))
        .build_ui_state(
            |ui, heights: &mut (f32, f32)| {
                let column = ui.available_height();
                let framed = filling_frame(ui, Frame::new().inner_margin(6.0), |ui| {
                    ui.label(text.as_str());
                });
                *heights = (column, framed.response.rect.height());
            },
            (0.0, 0.0),
        );
    h.run();
    *h.state()
}

#[test]
fn filling_frame_is_as_tall_as_the_column_for_short_and_long_text() {
    for text in ["1 item in view".to_owned(), "long ".repeat(60)] {
        let (column, frame) = measure(text);
        assert!(column > 0.0, "the column has height");
        assert!(
            (frame - column).abs() < 0.5,
            "frame {frame} should equal column {column}"
        );
    }
}
