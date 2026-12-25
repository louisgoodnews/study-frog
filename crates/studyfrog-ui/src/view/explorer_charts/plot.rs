//! The 30-day activity bar chart of the performance explorer.

use eframe::egui::{self, Rect, RichText, Role, Sense, WidgetInfo, vec2};
use studyfrog_report::explore::DayPoint;

use crate::model::ui_language::LangState;
use crate::theme::{palette_of, tint};
use crate::view::home_hero;
use crate::view::kit;
use crate::view::reports::i18n::{text, text_args};

/// Bars for the last days: the height is the number of reviews, the lower part the good ones.
pub(in crate::view) fn chart(days: &[DayPoint], lang: &LangState, ui: &mut egui::Ui) {
    kit::section(ui, &text(lang, "reports-exp-last-30"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        plot(days, lang, ui);
    });
}

/// Draws the reviews per day as a small chart with an accessible summary of the total and the active days.
fn plot(days: &[DayPoint], lang: &LangState, ui: &mut egui::Ui) {
    let total: u32 = days.iter().map(|d| d.reviews).sum();
    let active = days.iter().filter(|d| d.reviews > 0).count();
    let (total_s, active_s, days_s) = (
        total.to_string(),
        active.to_string(),
        days.len().to_string(),
    );
    let a11y = text_args(
        lang,
        "reports-exp-chart-a11y",
        &[
            ("total", &total_s),
            ("active", &active_s),
            ("days", &days_s),
        ],
    );
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 90.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, a11y.clone()));
    let pal = palette_of(ui);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, pal.surface);
    let most = days.iter().map(|d| d.reviews).max().unwrap_or(0).max(1) as f32;
    let width = rect.width() / days.len().max(1) as f32;
    for (i, d) in days.iter().enumerate() {
        if d.reviews == 0 {
            continue;
        }
        let height = (rect.height() - 8.0) * d.reviews as f32 / most;
        let left = rect.left() + i as f32 * width + 1.0;
        let bar = Rect::from_min_max(
            egui::pos2(left, rect.bottom() - 4.0 - height),
            egui::pos2(left + width - 2.0, rect.bottom() - 4.0),
        );
        painter.rect_filled(bar, 2.0, tint(pal.warning, 160));
        let good = bar.height() * d.good as f32 / d.reviews as f32;
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(bar.left(), bar.bottom() - good),
                bar.right_bottom(),
            ),
            2.0,
            pal.success,
        );
    }
    let caption = text_args(
        lang,
        "reports-exp-chart-caption",
        &[("total", &total_s), ("active", &active_s)],
    );
    ui.label(RichText::new(caption).small().color(pal.text_weak));
}
