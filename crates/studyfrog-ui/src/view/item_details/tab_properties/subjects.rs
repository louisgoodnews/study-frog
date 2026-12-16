//! The subjects row of the Properties tab: a stack picks its subjects, and an item shows its stack's.
use eframe::egui;
use studyfrog_md::doc::Doc;

use crate::editor::Editor;
use crate::msg::{EditAction, Msg, MsgEditor};
use crate::state::State;

use super::chip::chip;

/// A stack picks its subjects; an item shows the ones it takes from its stack, with their teachers.
pub(super) fn subject_rows(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let book = &state.subjects.book;
    if matches!(e.doc, Doc::Stack(_)) {
        ui.label("Subjects");
        if book.subjects.is_empty() {
            ui.weak("Add subjects in Settings.");
        }
        ui.horizontal_wrapped(|ui| {
            for s in &book.subjects {
                if chip(ui, e.form.subjects.contains(&s.name), ("Subject", &s.name)) {
                    let on = !e.form.subjects.contains(&s.name);
                    out.push(Msg::Editor(MsgEditor::Edit(EditAction::Subject(
                        s.name.clone(),
                        on,
                    ))));
                }
            }
        });
        return;
    }
    let Some(vault) = &state.vault else { return };
    let folder = e.path.rsplit_once('/').map_or("", |(f, _)| f);
    let names = studyfrog_service::subjects::stack_subjects(&vault.overview.stacks, folder);
    if names.is_empty() {
        return;
    }
    ui.label("Subjects (from the stack)");
    for (name, teacher) in studyfrog_service::subjects::subjects_with_teachers(book, &names) {
        match teacher {
            Some(t) => ui.label(format!("{name}, taught by {t}")),
            None => ui.label(name),
        };
    }
}
