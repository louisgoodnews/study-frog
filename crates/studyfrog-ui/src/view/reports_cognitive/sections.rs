//! Difficulty ranking and schedule comparison sections of the Cognitive profile tab.

use eframe::egui;
use studyfrog_service::cognitive_items::ItemDifficulty;
use studyfrog_service::schedule_compare::ScheduleCompare;

use crate::view::{home_hero, kit, redesign_parts};

/// The lowest and highest values on the difficulty scale.
const SCALE: (f64, f64) = (1.0, 10.0);

/// The items by estimated difficulty, hardest first, each with its bar on the 1 to 10 scale.
pub fn difficulty_list(ui: &mut egui::Ui, items: &[ItemDifficulty]) {
    kit::section(ui, "Estimated difficulty by item (1 easy to 10 hard)");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if items.is_empty() {
            kit::reading(ui, |ui| {
                ui.label("No item has timed answers yet. Each timed rating records one.")
            });
            return;
        }
        for it in items {
            difficulty_row(ui, it);
        }
    });
}

/// Draws one item of the difficulty report: its title, folder, number of answers and a bar showing its difficulty.
fn difficulty_row(ui: &mut egui::Ui, it: &ItemDifficulty) {
    let title = if it.title.is_empty() {
        "(item no longer indexed)"
    } else {
        it.title.as_str()
    };
    let place = if it.folder.is_empty() {
        String::new()
    } else {
        format!(" in {}", it.folder)
    };
    ui.label(format!(
        "{title}{place}: from {} answer{}",
        it.answers,
        if it.answers == 1 { "" } else { "s" }
    ));
    let share = ((it.difficulty - SCALE.0) / (SCALE.1 - SCALE.0)).clamp(0.0, 1.0) as f32;
    redesign_parts::progress_sized(ui, 200.0, 20.0, share, &format!("{:.1}", it.difficulty));
}

/// The intervals after the second review, with the plain prior against the calibrated start.
pub fn schedule(ui: &mut egui::Ui, c: Option<ScheduleCompare>) {
    kit::section(
        ui,
        "Adaptive schedule against the fixed one (second review)",
    );
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let Some(c) = c.filter(|c| c.items > 0) else {
            kit::reading(ui, |ui| {
                ui.label("No item has a second review yet, so there is nothing to compare.")
            });
            return;
        };
        ui.label(format!(
            "{} items. Interval: fixed prior {:.1} days, calibrated start {:.1} days ({} of {} differ).",
            c.items, c.fixed_days, c.calibrated_days, c.differ, c.items
        ));
        ui.label(format!(
            "Stability: fixed prior {:.2} days, calibrated start {:.2} days.",
            c.fixed_stability, c.calibrated_stability
        ));
        ui.label(
            "The first review is the same under both, since its stability depends on the rating only. The starting difficulty shapes the later reviews.",
        );
    });
}
