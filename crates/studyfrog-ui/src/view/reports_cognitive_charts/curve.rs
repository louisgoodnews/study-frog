//! A curve over time in the cognitive charts: a line through the points, scaled to a top value,
//! with labels for the top, zero and the last x.
use eframe::egui::{self, Align2, Pos2, Shape, Stroke, Vec2};

use super::frame::{area, axes, label};
use crate::theme::palette_of;

/// A curve over x (from zero to the last x) and y (from zero to `top`, which `top_label` names).
/// `end_label` is written under the last x, for example `week 3`.
pub fn curve(ui: &mut egui::Ui, points: &[(f32, f32)], top: f32, top_label: &str, end_label: &str) {
    let pal = palette_of(ui);
    let (r, painter) = area(ui);
    axes(&painter, r, pal.border);
    let last = points.iter().fold(1.0_f32, |m, (x, _)| m.max(*x));
    let top = top.max(f32::EPSILON);
    let at = |x: f32, y: f32| {
        Pos2::new(
            r.left() + x / last * r.width(),
            r.bottom() - (y / top).clamp(0.0, 1.0) * r.height(),
        )
    };
    let pts: Vec<Pos2> = points.iter().map(|(x, y)| at(*x, *y)).collect();
    if pts.len() > 1 {
        painter.add(Shape::line(pts.clone(), Stroke::new(2.0, pal.accent)));
    }
    for p in pts {
        painter.circle_filled(p, 3.0, pal.accent);
    }
    label(
        &painter,
        r.left_top() - Vec2::new(4.0, 0.0),
        Align2::RIGHT_TOP,
        top_label,
        pal.text_weak,
    );
    label(
        &painter,
        r.left_bottom() - Vec2::new(4.0, 0.0),
        Align2::RIGHT_BOTTOM,
        "0",
        pal.text_weak,
    );
    label(
        &painter,
        r.right_bottom() + Vec2::new(0.0, 4.0),
        Align2::RIGHT_TOP,
        end_label,
        pal.text_weak,
    );
}
