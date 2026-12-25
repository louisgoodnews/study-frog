//! The choice rows of the Properties tab: priority, status and difficulty.
use eframe::egui;
use studyfrog_core::event::{Difficulty, difficulty_name};
use studyfrog_core::priority::{PRIORITIES, priority_name};

use crate::editor::Editor;
use crate::model::ui_language::{LangState, label};
use crate::msg::{EditAction, Msg, MsgEditor};
use crate::state::State;

use super::chip::chip;

/// The priority row: inherit, or one of the priorities as a chip.
pub(super) fn priority_row(lang: &LangState, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let group = label(lang, "ui-items-props-priority-label");
    ui.label(group.as_ref());
    ui.horizontal_wrapped(|ui| {
        let inherit = label(lang, "ui-items-props-inherit");
        if chip(ui, e.form.priority.is_none(), (&group, &inherit)) {
            out.push(Msg::Editor(MsgEditor::Edit(EditAction::Priority(None))));
        }
        for p in PRIORITIES {
            if chip(ui, e.form.priority == Some(p), (&group, priority_name(p))) {
                out.push(Msg::Editor(MsgEditor::Edit(EditAction::Priority(Some(p)))));
            }
        }
    });
}

/// The status menu; an item with no stored status shows what its history makes of it.
pub(super) fn status_row(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(label(&state.lang, "ui-items-props-status-label"));
    let derived = state
        .browser
        .items
        .iter()
        .find(|i| i.path == e.path)
        .map(|i| i.status);
    if let Some(choice) = crate::view::status_ui::status_menu(ui, e.form.status, derived) {
        out.push(Msg::Editor(MsgEditor::Edit(EditAction::Status(choice))));
    }
}

/// The difficulty row: inherit, or one of the three difficulties as a chip.
pub(super) fn difficulty_row(lang: &LangState, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let group = label(lang, "ui-items-props-difficulty-label");
    ui.label(group.as_ref());
    ui.horizontal_wrapped(|ui| {
        let inherit = label(lang, "ui-items-props-inherit");
        if chip(ui, e.form.difficulty.is_none(), (&group, &inherit)) {
            out.push(Msg::Editor(MsgEditor::Edit(EditAction::Difficulty(None))));
        }
        for d in [Difficulty::Easy, Difficulty::Medium, Difficulty::Difficult] {
            if chip(
                ui,
                e.form.difficulty == Some(d),
                (&group, difficulty_name(d)),
            ) {
                out.push(Msg::Editor(MsgEditor::Edit(EditAction::Difficulty(Some(
                    d,
                )))));
            }
        }
    });
}
