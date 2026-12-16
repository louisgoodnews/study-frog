//! The ink strokes over the page: the saved strokes of the page and the one being drawn.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use studyfrog_config::pdf_ink::{DEFAULT_INK_COLOR, DEFAULT_INK_WIDTH, InkPoint};

use crate::pdf_types::PdfView;
use crate::pdf_ui::ink;

/// The colour of a saved ink stroke, by its name: blue and red, else black.
fn ink_color(name: &str) -> Color32 {
    match name {
        "blue" => Color32::from_rgb(20, 80, 200),
        "red" => Color32::from_rgb(200, 30, 30),
        _ => Color32::BLACK,
    }
}

/// Draw one stroke as segments at the current zoom; a single point is a dot.
fn paint_points(ui: &egui::Ui, rect: Rect, logical: f32, points: &[InkPoint], stroke: Stroke) {
    let origin = (rect.min.x, rect.min.y);
    let at = |p: &InkPoint| {
        let (x, y) = ink::to_screen((p.x, p.y), origin, logical);
        Pos2::new(x, y)
    };
    match points {
        [only] => {
            ui.painter()
                .circle_filled(at(only), stroke.width / 2.0, stroke.color);
        }
        _ => {
            for w in points.windows(2) {
                ui.painter().line_segment([at(&w[0]), at(&w[1])], stroke);
            }
        }
    }
}

/// Draw the strokes of the shown page and the stroke being drawn over the page picture.
pub fn paint_ink(view: &PdfView, ui: &egui::Ui, rect: Rect, logical: f32) {
    for s in view.ink.iter().filter(|s| s.page == view.page) {
        let stroke = Stroke::new(s.width * logical, ink_color(&s.color));
        paint_points(ui, rect, logical, &s.points, stroke);
    }
    let draft = Stroke::new(DEFAULT_INK_WIDTH * logical, ink_color(DEFAULT_INK_COLOR));
    paint_points(ui, rect, logical, &view.ink_draft, draft);
}
