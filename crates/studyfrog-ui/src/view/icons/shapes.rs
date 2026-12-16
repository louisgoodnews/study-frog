//! The shapes that several icons share: an arc, the corners of a frame, a bell and a gear.

use eframe::egui::{self, Pos2, Stroke};

/// Points on an ellipse arc, angles in degrees (0 = right, 90 = down).
pub(super) fn arc(center: Pos2, rx: f32, ry: f32, from: f32, to: f32) -> Vec<Pos2> {
    (0..=16)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / 16.0).to_radians();
            Pos2::new(center.x + rx * a.cos(), center.y + ry * a.sin())
        })
        .collect()
}

/// Four corner brackets around the centre, the Zen mode glyph.
pub(super) fn corners(p: &egui::Painter, c: Pos2, stroke: Stroke) {
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = Pos2::new(c.x + 7.0 * sx, c.y + 6.0 * sy);
        let along = Pos2::new(corner.x - 4.0 * sx, corner.y);
        let down = Pos2::new(corner.x, corner.y - 4.0 * sy);
        p.add(egui::Shape::line(vec![along, corner, down], stroke));
    }
}

/// A bell: a dome with a flared rim and a clapper.
pub(super) fn bell(p: &egui::Painter, c: Pos2, stroke: Stroke) {
    let mut outline = vec![
        Pos2::new(c.x - 8.0, c.y + 5.0),
        Pos2::new(c.x - 6.0, c.y + 3.0),
    ];
    outline.extend(arc(Pos2::new(c.x, c.y - 1.0), 6.0, 7.0, 180.0, 360.0));
    outline.extend([
        Pos2::new(c.x + 6.0, c.y + 3.0),
        Pos2::new(c.x + 8.0, c.y + 5.0),
        Pos2::new(c.x - 8.0, c.y + 5.0),
    ]);
    p.add(egui::Shape::line(outline, stroke));
    p.circle_stroke(Pos2::new(c.x, c.y + 8.0), 1.8, stroke);
}

/// A gear: a ring with eight teeth and a centre dot.
pub(super) fn gear(p: &egui::Painter, c: Pos2, stroke: Stroke) {
    p.circle_stroke(c, 5.0, stroke);
    for k in 0..8 {
        let a = (k as f32 * 45.0).to_radians();
        let (dx, dy) = (a.cos(), a.sin());
        p.line_segment(
            [
                Pos2::new(c.x + 6.0 * dx, c.y + 6.0 * dy),
                Pos2::new(c.x + 8.5 * dx, c.y + 8.5 * dy),
            ],
            Stroke::new(2.5, stroke.color),
        );
    }
    p.circle_filled(c, 1.8, stroke.color);
}
