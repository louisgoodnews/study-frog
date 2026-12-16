//! The stat cards, the priority bars and the types table of a stack's summary.

use super::*;

/// The four figures across the top of the summary: completed, updated, created and due soon.
pub(super) fn cards(s: &StackSummary, ui: &mut egui::Ui) {
    let figures = [
        (
            s.completed,
            format!("completed in the last {WINDOW_DAYS} days"),
        ),
        (s.updated, format!("updated in the last {WINDOW_DAYS} days")),
        (s.created, format!("created in the last {WINDOW_DAYS} days")),
        (s.due_soon, format!("due in the next {WINDOW_DAYS} days")),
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
            label: priority_name(*p).to_owned(),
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
            for (name, n) in [
                ("Notes", s.types[0]),
                ("Cards", s.types[1]),
                ("Questions", s.types[2]),
            ] {
                ui.label(name);
                ui.label(n.to_string());
                ui.end_row();
            }
        });
}
