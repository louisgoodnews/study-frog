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

/// Draw the strokes of the shown page, highlight selected strokes, paint the active draft and marquee rectangle.
pub fn paint_ink(view: &PdfView, ui: &egui::Ui, rect: Rect, logical: f32) {
    let highlight = Color32::from_rgba_unmultiplied(35, 130, 230, 110);
    for s in view.ink.iter().filter(|s| s.page == view.page) {
        if view.selected_strokes.contains(&s.id) {
            let halo = Stroke::new(s.width * logical + 5.0, highlight);
            paint_points(ui, rect, logical, &s.points, halo);
        }
        let stroke = Stroke::new(s.width * logical, ink_color(&s.color));
        paint_points(ui, rect, logical, &s.points, stroke);
    }
    let draft = Stroke::new(DEFAULT_INK_WIDTH * logical, ink_color(DEFAULT_INK_COLOR));
    paint_points(ui, rect, logical, &view.ink_draft, draft);
    if let Some([x0, y0, x1, y1]) = view.ink_select_rect {
        let origin = (rect.min.x, rect.min.y);
        let a = ink::to_screen((x0, y0), origin, logical);
        let b = ink::to_screen((x1, y1), origin, logical);
        let marquee = Rect::from_two_pos(Pos2::new(a.0, a.1), Pos2::new(b.0, b.1));
        ui.painter().rect_filled(
            marquee,
            0.0,
            Color32::from_rgba_unmultiplied(35, 130, 230, 35),
        );
        ui.painter().rect_stroke(
            marquee,
            0.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
}
