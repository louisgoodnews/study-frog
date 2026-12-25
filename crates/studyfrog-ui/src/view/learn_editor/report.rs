//! The custom report of the open learn mode (STORY-0198, opt-in): read only when asked for, and shown with the mode
//! alone. Built-in reports never include these runs.

use eframe::egui::{self, RichText};

use crate::learn_editor::{LearnEditor, LearnMsg};
use crate::msg::Msg;
use crate::view::games::{ui_text, ui_text_args};

/// The "Show report" button, and the report once it has been read.
pub fn section(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(ui_text("ui-editor-learn-report-heading")).strong());
        if ui
            .add_enabled(
                e.file.is_some(),
                egui::Button::new(ui_text("ui-editor-learn-report-show")),
            )
            .on_hover_text(ui_text("ui-editor-learn-report-show-hint"))
            .clicked()
        {
            out.push(Msg::Learn(LearnMsg::ShowReport));
        }
    });
    let Some(r) = &e.report else { return };
    ui.label(summary_line(r.runs, r.finished, r.items));
    list(ui, &ui_text("ui-editor-learn-report-visits"), &r.visits);
    list(ui, &ui_text("ui-editor-learn-report-ratings"), &r.ratings);
    list(ui, &ui_text("ui-editor-learn-report-branches"), &r.branches);
}

/// "N runs (M finished), K items reached." with each noun singular for 1.
fn summary_line(runs: i64, finished: i64, items: i64) -> String {
    let runs_text = crate::view::help::tr_count_args(
        "ui-editor-learn-report-runs",
        "n",
        usize::try_from(runs.max(0)).unwrap_or(usize::MAX),
        &[],
    );
    let items_text = crate::view::help::tr_count_args(
        "ui-editor-learn-report-items",
        "n",
        usize::try_from(items.max(0)).unwrap_or(usize::MAX),
        &[],
    );
    let fin_s = finished.to_string();
    ui_text_args(
        "ui-editor-learn-report-counts",
        &[
            ("runs", &runs_text),
            ("finished", &fin_s),
            ("items", &items_text),
        ],
    )
}

/// Draws a titled list of name and count pairs, or nothing when the list is empty.
fn list(ui: &mut egui::Ui, title: &str, rows: &[(String, i64)]) {
    if rows.is_empty() {
        return;
    }
    ui.weak(title);
    ui.horizontal_wrapped(|ui| {
        for (name, n) in rows {
            ui.monospace(format!("{name}: {n}"));
            ui.add_space(8.0);
        }
    });
}

#[cfg(test)]
mod tests;
