//! The day ticks and their dates along the top of the roadmap chart.

use eframe::egui::{self, Align2, Rect, Stroke, pos2};
use studyfrog_core::civil::{date_from_days, format_date};

use crate::theme::{palette_of, tint};

/// Draw the day ticks and their dates along the axis, only where they are in view.
pub(super) fn axis_ticks(
    ui: &egui::Ui,
    canvas: Rect,
    (from, to): (i64, i64),
    (ppd, step): (f32, i64),
    view_x: (f32, f32),
) {
    let pal = palette_of(ui);
    let first = from - from.rem_euclid(step) + step;
    let mut day = first;
    while day <= to {
        let x = canvas.left() + (day - from) as f32 * ppd;
        if x >= view_x.0 - 80.0 && x <= view_x.1 {
            let text = format_date(date_from_days(day));
            ui.painter().text(
                pos2(x + 2.0, canvas.top() + 2.0),
                Align2::LEFT_TOP,
                text,
                crate::typo::font(ui, crate::typo::Tier::Caption),
                pal.text_weak,
            );
            ui.painter().line_segment(
                [pos2(x, canvas.top()), pos2(x, canvas.bottom())],
                Stroke::new(0.5, tint(pal.border, 120)),
            );
        }
        day += step;
    }
}
