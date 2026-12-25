//! The subjects row of the Properties tab: a stack picks its subjects, and an item shows its stack's.
use eframe::egui;
use studyfrog_md::doc::Doc;

use crate::editor::Editor;
use crate::model::ui_language::{label, label_args};
use crate::msg::{EditAction, Msg, MsgEditor};
use crate::state::State;

use super::chip::chip;

/// A stack picks its subjects; an item shows the ones it takes from its stack, with their teachers.
pub(super) fn subject_rows(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let book = &state.subjects.book;
    let lang = &state.lang;
    if matches!(e.doc, Doc::Stack(_)) {
        ui.label(label(lang, "ui-items-props-subjects-label"));
        if book.subjects.is_empty() {
            ui.weak(label(lang, "ui-items-props-subjects-empty"));
        }
        let group = label(lang, "ui-items-props-subject-a11y");
        ui.horizontal_wrapped(|ui| {
            for s in &book.subjects {
                if chip(ui, e.form.subjects.contains(&s.name), (&group, &s.name)) {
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
    ui.label(label(lang, "ui-items-props-subjects-from-stack"));
    for (name, teacher) in studyfrog_service::subjects::subjects_with_teachers(book, &names) {
        match teacher {
            Some(t) => ui.label(label_args(
                lang,
                "ui-items-props-subject-taught-by",
                &[("name", &name), ("teacher", &t)],
            )),
            None => ui.label(name),
        };
    }
}
