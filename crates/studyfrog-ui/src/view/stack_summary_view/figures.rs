//! The stat cards, the priority bars and the types table of a stack's summary.

use super::*;
use crate::view::help::{tr, tr_args};

/// Localised name of a priority level.
fn priority_label(p: studyfrog_core::priority::Priority) -> String {
    use studyfrog_core::priority::Priority;
    tr(match p {
        Priority::Lowest => "ui-items-priority-lowest",
        Priority::Low => "ui-items-priority-low",
        Priority::Medium => "ui-items-priority-medium",
        Priority::High => "ui-items-priority-high",
        Priority::Highest => "ui-items-priority-highest",
    })
}

/// The four figures across the top of the summary: completed, updated, created and due soon.
pub(super) fn cards(s: &StackSummary, ui: &mut egui::Ui) {
    let days = WINDOW_DAYS.to_string();
    let figures = [
        (
            s.completed,
            tr_args("ui-items-summary-completed", &[("days", &days)]),
        ),
        (
            s.updated,
            tr_args("ui-items-summary-updated", &[("days", &days)]),
        ),
        (
            s.created,
            tr_args("ui-items-summary-created", &[("days", &days)]),
        ),
        (
            s.due_soon,
            tr_args("ui-items-summary-due-soon", &[("days", &days)]),
        ),
    ];
    ui.columns(figures.len(), |cols| {
        for (col, (n, caption)) in cols.iter_mut().zip(&figures) {
            crate::view::home_hero::card(col, |ui| {
                ui.set_width(ui.available_width());
                kit::stat(ui, &n.to_string(), caption)
            });
        }
    });
}

/// The priorities as bars, one for each priority, with their counts.
pub(super) fn priorities(s: &StackSummary, ui: &mut egui::Ui) {
    let top = s.priorities.iter().copied().max().unwrap_or(0).max(1) as f32;
    let rows: Vec<kit::BarRow> = PRIORITIES
        .iter()
        .zip(s.priorities)
        .map(|(p, n)| kit::BarRow {
            label: priority_label(*p),
            fraction: n as f32 / top,
            text: n.to_string(),
            color: None,
        })
        .collect();
    kit::bar_rows(ui, "stack-priorities", &rows);
}

/// The count of notes, cards and questions as a two-column table.
pub(super) fn types(s: &StackSummary, ui: &mut egui::Ui) {
    egui::Grid::new("stack-types")
        .num_columns(2)
        .spacing([32.0, 8.0])
        .show(ui, |ui| {
            for (key, n) in [
                ("ui-items-summary-notes", s.types[0]),
                ("ui-items-summary-cards", s.types[1]),
                ("ui-items-summary-questions", s.types[2]),
            ] {
                ui.label(tr(key));
                ui.label(n.to_string());
                ui.end_row();
            }
        });
}
