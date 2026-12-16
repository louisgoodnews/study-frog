//! The Summary tab of a stack: draws the cards, the exam pacer and the columns of lists.

use super::*;

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let held = state
        .library
        .stack_view
        .summary
        .as_ref()
        .filter(|(f, _, _)| f == folder);
    let Some((_, _, s)) = held else {
        ui.label("Reading the summary…");
        return;
    };
    let now_ms = state.wall_ms;
    cards(s, ui);
    if let Some(p) = crate::view::report_pacer::of_stack(state, folder) {
        kit::section(ui, "Exam pacer");
        crate::view::report_pacer::draw(p, ui);
    }
    ui.columns(2, |cols| {
        let (left, right) = cols.split_at_mut(1);
        let (left, right) = (&mut left[0], &mut right[0]);
        kit::group(left, "Status overview", |ui| ring(s, ui));
        kit::group(left, "Activity", |ui| feed(s, now_ms, ui, out));
        kit::group(right, "Priorities", |ui| priorities(s, ui));
        kit::group(right, "Types", |ui| types(s, ui));
        kit::group(right, "Sub-stacks", |ui| {
            if s.substacks.is_empty() {
                ui.weak("No stacks inside this one.");
            }
            for sub in &s.substacks {
                substack(sub, ui, out);
            }
        });
    });
}
