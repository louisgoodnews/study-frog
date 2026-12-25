//! Difficulty ranking and schedule comparison sections of the Cognitive profile tab.

use eframe::egui;
use studyfrog_service::cognitive_items::ItemDifficulty;
use studyfrog_service::schedule_compare::ScheduleCompare;

use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args, text_count};
use crate::view::{home_hero, kit, redesign_parts};

/// The lowest and highest values on the difficulty scale.
const SCALE: (f64, f64) = (1.0, 10.0);

/// The items by estimated difficulty, hardest first, each with its bar on the 1 to 10 scale.
pub fn difficulty_list(ui: &mut egui::Ui, lang: &LangState, items: &[ItemDifficulty]) {
    kit::section(ui, &text(lang, "reports-cog-difficulty-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if items.is_empty() {
            kit::reading(ui, |ui| {
                ui.label(text(lang, "reports-cog-difficulty-empty"))
            });
            return;
        }
        for it in items {
            difficulty_row(ui, lang, it);
        }
    });
}

/// Draws one item of the difficulty report: its title, folder, number of answers and a bar showing its difficulty.
fn difficulty_row(ui: &mut egui::Ui, lang: &LangState, it: &ItemDifficulty) {
    let title = if it.title.is_empty() {
        text(lang, "reports-cog-item-unindexed").into_owned()
    } else {
        it.title.clone()
    };
    let item = if it.folder.is_empty() {
        title
    } else {
        text_args(
            lang,
            "reports-cog-item-in",
            &[("title", &title), ("folder", &it.folder)],
        )
    };
    let answers = text_count(lang, "reports-cog-answers-count", "n", it.answers, &[]);
    ui.label(text_args(
        lang,
        "reports-cog-difficulty-item",
        &[("item", &item), ("answers", &answers)],
    ));
    let share = ((it.difficulty - SCALE.0) / (SCALE.1 - SCALE.0)).clamp(0.0, 1.0) as f32;
    redesign_parts::progress_sized(ui, 200.0, 20.0, share, &format!("{:.1}", it.difficulty));
}

/// The intervals after the second review, with the plain prior against the calibrated start.
pub fn schedule(ui: &mut egui::Ui, lang: &LangState, c: Option<ScheduleCompare>) {
    kit::section(ui, &text(lang, "reports-cog-schedule-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let Some(c) = c.filter(|c| c.items > 0) else {
            kit::reading(ui, |ui| ui.label(text(lang, "reports-cog-schedule-empty")));
            return;
        };
        let (items, fixed, calibrated, differ, total) = (
            c.items.to_string(),
            format!("{:.1}", c.fixed_days),
            format!("{:.1}", c.calibrated_days),
            c.differ.to_string(),
            c.items.to_string(),
        );
        ui.label(text_args(
            lang,
            "reports-cog-schedule-interval",
            &[
                ("items", &items),
                ("fixed", &fixed),
                ("calibrated", &calibrated),
                ("differ", &differ),
                ("total", &total),
            ],
        ));
        let (fixed_s, cal_s) = (
            format!("{:.2}", c.fixed_stability),
            format!("{:.2}", c.calibrated_stability),
        );
        ui.label(text_args(
            lang,
            "reports-cog-schedule-stability",
            &[("fixed", &fixed_s), ("calibrated", &cal_s)],
        ));
        ui.label(text(lang, "reports-cog-schedule-note"));
    });
}
