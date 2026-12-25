//! The latency scatter: each answer as a point of the time the words should take against the time
//! it took, with the diagonal of equal times.
use eframe::egui::{self, Align2, Pos2, Stroke, Vec2};

use super::frame::{area, axes, label};
use crate::theme::palette_of;
use crate::view::help::{tr, tr_args};

/// Each answer as a point: the time the words should take against the time it took. Points under
/// the dashed diagonal were answered faster than expected.
pub fn latency_scatter(ui: &mut egui::Ui, points: &[(f32, f32)]) {
    let pal = palette_of(ui);
    let (r, painter) = area(ui);
    axes(&painter, r, pal.border);
    let top = points.iter().fold(1.0_f32, |m, (x, y)| m.max(*x).max(*y));
    let at = |x: f32, y: f32| {
        Pos2::new(
            r.left() + x / top * r.width(),
            r.bottom() - y / top * r.height(),
        )
    };
    painter.line_segment(
        [at(0.0, 0.0), at(top, top)],
        Stroke::new(1.0, pal.border.gamma_multiply(0.6)),
    );
    for (x, y) in points {
        painter.circle_filled(at(*x, *y), 2.5, pal.accent.gamma_multiply(0.7));
    }
    let top_s = format!("{top:.0}");
    label(
        &painter,
        r.left_bottom() + Vec2::new(0.0, 4.0),
        Align2::LEFT_TOP,
        &tr("reports-cog-scatter-zero"),
        pal.text_weak,
    );
    label(
        &painter,
        r.right_bottom() + Vec2::new(0.0, 4.0),
        Align2::RIGHT_TOP,
        &tr_args("reports-cog-scatter-words-top", &[("top", &top_s)]),
        pal.text_weak,
    );
    label(
        &painter,
        r.left_top() - Vec2::new(4.0, 0.0),
        Align2::RIGHT_TOP,
        &tr_args("reports-cog-scatter-answer-top", &[("top", &top_s)]),
        pal.text_weak,
    );
}
