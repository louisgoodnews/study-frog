//! The status ring of a stack's summary: one arc per status, with the legend beside it.

use super::*;

/// A ring of one arc per status; the legend beside it says each name, count and share.
pub(super) fn ring(s: &StackSummary, ui: &mut egui::Ui) {
    let total: usize = s.statuses.iter().sum();
    let pal = palette_of(ui);
    let colors = [
        pal.text_weak,
        pal.accent,
        pal.success,
        pal.border,
        pal.warning,
    ];
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(120.0, 120.0), egui::Sense::hover());
        let (center, radius) = (rect.center(), 50.0);
        let mut from = -TAU / 4.0;
        for (i, n) in s.statuses.iter().enumerate().filter(|(_, n)| **n > 0) {
            let sweep = TAU * *n as f32 / total.max(1) as f32;
            let steps = ((sweep / TAU) * 64.0).ceil().max(2.0) as usize;
            let points: Vec<egui::Pos2> = (0..=steps)
                .map(|k| {
                    let a = from + sweep * k as f32 / steps as f32;
                    center + vec2(a.cos(), a.sin()) * radius
                })
                .collect();
            ui.painter()
                .add(egui::Shape::line(points, Stroke::new(14.0, colors[i])));
            from += sweep;
        }
        ui.painter().text(
            center,
            egui::Align2::CENTER_CENTER,
            total.to_string(),
            crate::typo::font(ui, crate::typo::Tier::Heading),
            pal.text,
        );
        ui.vertical(|ui| {
            ui.label(crate::view::help::tr_count_args(
                "ui-items-summary-total",
                "n",
                total,
                &[],
            ));
            for (st, n) in STATUSES.iter().zip(s.statuses) {
                let share = (n * 100).checked_div(total).unwrap_or(0);
                let count_s = n.to_string();
                let share_s = share.to_string();
                ui.label(crate::view::help::tr_args(
                    "ui-items-summary-status-row",
                    &[
                        ("status", status_label(*st)),
                        ("count", &count_s),
                        ("share", &share_s),
                    ],
                ));
            }
        });
    });
}
