//! The answer-time histogram in the cognitive charts: counts per bin as bars from zero, with the
//! bin starts along the bottom.
use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

use super::frame::{area, axes, label};
use crate::theme::palette_of;
use crate::view::help::{tr_args, tr_count_args};

/// Counts per bin as bars from zero. Bin `i` starts at `i * bin_s` seconds; the last bin holds
/// everything longer, and its label ends in `+`.
pub fn bars(ui: &mut egui::Ui, counts: &[u32], bin_s: u32) {
    let pal = palette_of(ui);
    let (r, painter) = area(ui);
    axes(&painter, r, pal.border);
    let top = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
    let slot = r.width() / counts.len().max(1) as f32;
    for (i, count) in counts.iter().enumerate() {
        let x0 = r.left() + i as f32 * slot + slot * 0.15;
        let x1 = r.left() + (i as f32 + 1.0) * slot - slot * 0.15;
        let h = *count as f32 / top * r.height();
        let bar = Rect::from_min_max(Pos2::new(x0, r.bottom() - h), Pos2::new(x1, r.bottom()));
        painter.rect_filled(bar, 2.0, pal.accent.gamma_multiply(0.7));
        let start = i as u32 * bin_s;
        let text = if i + 1 == counts.len() {
            tr_args("reports-cog-bin-plus", &[("start", &start.to_string())])
        } else {
            format!("{start}")
        };
        label(
            &painter,
            Pos2::new((x0 + x1) / 2.0, r.bottom() + 4.0),
            Align2::CENTER_TOP,
            &text,
            pal.text_weak,
        );
    }
    let top_count = counts.iter().copied().max().unwrap_or(0).max(1) as usize;
    label(
        &painter,
        r.left_top() - Vec2::new(4.0, 0.0),
        Align2::RIGHT_TOP,
        &tr_count_args("reports-cog-answers-count", "n", top_count, &[]),
        pal.text_weak,
    );
}
