//! Paints the strokes of one icon into its square: the picture that each glyph shows.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, vec2};

use super::Glyph;
use super::shapes::{arc, bell, corners, gear};

/// Paints the strokes of `glyph`, centred in `rect`, in `color`.
pub(super) fn paint(ui: &egui::Ui, rect: Rect, glyph: Glyph, color: Color32) {
    let p = ui.painter();
    let c = rect.center();
    let stroke = Stroke::new(1.5, color);
    match glyph {
        Glyph::Sidebar => {
            let frame = Rect::from_center_size(c, vec2(16.0, 14.0));
            p.rect_stroke(frame, 2.0, stroke, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    Pos2::new(frame.left() + 5.5, frame.top()),
                    Pos2::new(frame.left() + 5.5, frame.bottom()),
                ],
                stroke,
            );
        }
        Glyph::Grid => {
            for (dx, dy) in [(-4.5, -4.5), (4.5, -4.5), (-4.5, 4.5), (4.5, 4.5)] {
                let cell = Rect::from_center_size(Pos2::new(c.x + dx, c.y + dy), vec2(6.0, 6.0));
                p.rect_stroke(cell, 1.5, stroke, egui::StrokeKind::Inside);
            }
        }
        Glyph::Focus => corners(p, c, stroke),
        Glyph::Bell => bell(p, c, stroke),
        Glyph::Gear => gear(p, c, stroke),
        Glyph::Person => {
            p.circle_stroke(Pos2::new(c.x, c.y - 4.0), 4.0, stroke);
            let shoulders: Vec<Pos2> = arc(Pos2::new(c.x, c.y + 8.0), 8.0, 6.5, 180.0, 360.0);
            p.add(egui::Shape::line(shoulders, stroke));
        }
        Glyph::Back | Glyph::Forward => {
            let s = if glyph == Glyph::Back { -1.0 } else { 1.0 };
            let tip = Pos2::new(c.x + 6.0 * s, c.y);
            p.line_segment([Pos2::new(c.x - 6.0 * s, c.y), tip], stroke);
            p.line_segment([Pos2::new(c.x + 1.0 * s, c.y - 6.0), tip], stroke);
            p.line_segment([Pos2::new(c.x + 1.0 * s, c.y + 6.0), tip], stroke);
        }
        Glyph::History => {
            p.circle_stroke(c, 8.0, stroke);
            p.line_segment([c, Pos2::new(c.x, c.y - 5.0)], stroke);
            p.line_segment([c, Pos2::new(c.x + 4.0, c.y + 2.5)], stroke);
        }
        Glyph::Timer => {
            let m = Pos2::new(c.x, c.y + 1.5);
            p.circle_stroke(m, 7.0, stroke);
            p.line_segment(
                [
                    Pos2::new(c.x - 2.5, c.y - 8.5),
                    Pos2::new(c.x + 2.5, c.y - 8.5),
                ],
                stroke,
            );
            p.line_segment([m, Pos2::new(m.x + 3.0, m.y - 4.0)], stroke);
        }
        Glyph::Close => {
            let d = 5.0;
            p.line_segment(
                [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                stroke,
            );
            p.line_segment(
                [Pos2::new(c.x - d, c.y + d), Pos2::new(c.x + d, c.y - d)],
                stroke,
            );
        }
        Glyph::Help => {
            p.text(
                c,
                Align2::CENTER_CENTER,
                "?",
                FontId::proportional(17.0),
                color,
            );
        }
    }
}
