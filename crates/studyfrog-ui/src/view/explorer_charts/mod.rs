//! The tiles, rating bars and activity chart of the performance explorer.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, FontId};
use studyfrog_report::explore::Perf;

use crate::model::ui_language::LangState;
use crate::theme::palette_of;
use crate::view::explorer::{day_of, minutes, percent, seconds};
use crate::view::home_hero;
use crate::view::kit;
use crate::view::reports::i18n::{text, text_args};

mod plot;

pub(super) use plot::chart;

/// The six figures of the performance explorer. The tiles wrap onto a new line when the card is narrow, so a
/// figure never overflows the card or squeezes its caption into a column of letters (TASK-0328).
pub(super) fn tiles(p: &Perf, lang: &LangState, ui: &mut egui::Ui) {
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            tile(
                ui,
                &p.reviews.to_string(),
                &text(lang, "reports-exp-tile-reviews"),
            );
            tile(
                ui,
                &p.items.to_string(),
                &text(lang, "reports-exp-tile-items"),
            );
            tile(ui, &percent(p), &text(lang, "reports-exp-tile-good"));
            tile(
                ui,
                &p.median_ms.map_or("-".to_owned(), seconds),
                &text(lang, "reports-exp-tile-median"),
            );
            tile(
                ui,
                &minutes(p.total_ms),
                &text(lang, "reports-exp-tile-time"),
            );
            tile(ui, &day_of(p.last_ms), &text(lang, "reports-exp-tile-last"));
        });
    });
}

/// One figure and its caption as a single label of two lines. A label is a widget whose width is known before it is
/// placed, so `horizontal_wrapped` moves it to a new line when the row is full. A `ui.vertical` child would not wrap.
fn tile(ui: &mut egui::Ui, value: &str, caption: &str) {
    let pal = palette_of(ui);
    let big = FontId::proportional(crate::typo::size(ui, crate::typo::Tier::Heading));
    let body = FontId::proportional(crate::typo::size(ui, crate::typo::Tier::Body));
    let mut job = LayoutJob::default();
    job.append(value, 0.0, TextFormat::simple(big, pal.text));
    job.append("\n", 0.0, TextFormat::simple(body.clone(), pal.text_weak));
    job.append(caption, 0.0, TextFormat::simple(body, pal.text_weak));
    ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
    ui.add_space(18.0);
}

/// Draws the bars showing how the reviews were rated, from Again to Easy.
pub(super) fn ratings(p: &Perf, lang: &LangState, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let colors = [pal.danger, pal.warning, pal.success, pal.accent];
    kit::section(ui, &text(lang, "reports-exp-ratings-heading"));
    let keys = ["rating-again", "rating-hard", "rating-good", "rating-easy"];
    let rows: Vec<kit::BarRow> = keys
        .into_iter()
        .enumerate()
        .map(|(i, key)| {
            let name = text(lang, key);
            let count = p.ratings[i].to_string();
            kit::BarRow {
                label: text_args(
                    lang,
                    "reports-exp-rating-bar",
                    &[("name", name.as_ref()), ("count", &count)],
                ),
                fraction: if p.reviews == 0 {
                    0.0
                } else {
                    p.ratings[i] as f32 / p.reviews as f32
                },
                text: String::new(),
                color: Some(colors[i]),
            }
        })
        .collect();
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        kit::bar_rows(ui, "explorer-ratings", &rows);
    });
}
