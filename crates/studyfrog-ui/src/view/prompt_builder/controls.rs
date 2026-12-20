//! The Builder's removal and undo controls (EPIC-095 removal and undo): the Delete button for the selection, the Undo button,
//! the notice of a graph left without a trigger, and the keys Delete and Ctrl+Z. Each turns input into an `EditMsg`.

use eframe::egui;

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::prompt_edit::{EditMsg, EditView, Notice, Selection, can_undo};
use crate::prompts_ui::PromptsMsg;

/// Shows the Delete and Undo buttons and the notice of the last change, if any.
pub fn show(ui: &mut egui::Ui, lang: &LangState, edit: &EditView, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let delete = remove_selected(edit);
        let text = label(lang, "graph-edit-delete").into_owned();
        let hint = label(lang, "graph-edit-select-hint").into_owned();
        if ui
            .add_enabled(delete.is_some(), egui::Button::new(text))
            .on_hover_text(hint)
            .clicked()
        {
            out.extend(delete.map(send));
        }
        let text = label(lang, "graph-edit-undo").into_owned();
        let hint = label(lang, "graph-edit-undo-hint").into_owned();
        if ui
            .add_enabled(can_undo(&edit.history), egui::Button::new(text))
            .on_hover_text(hint)
            .clicked()
        {
            out.push(send(EditMsg::Undo));
        }
    });
    if let Some(Notice::NoTrigger) = edit.notice {
        ui.label(label(lang, "graph-edit-no-trigger").into_owned());
    }
}

/// Reads the keys: Delete removes the selection, Ctrl+Z undoes the last change. Nothing is read while a text field has
/// focus, so typing in the palette is not taken as a command.
pub fn keys(ui: &egui::Ui, edit: &EditView, out: &mut Vec<Msg>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let (delete, undo) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::Delete),
            i.modifiers.command && i.key_pressed(egui::Key::Z),
        )
    });
    if delete {
        out.extend(remove_selected(edit).map(send));
    }
    if undo && can_undo(&edit.history) {
        out.push(send(EditMsg::Undo));
    }
}

/// The message that removes the selected node or edge, if something is selected.
pub fn remove_selected(edit: &EditView) -> Option<EditMsg> {
    match edit.selection.as_ref()? {
        Selection::Node(id) => Some(EditMsg::RemoveNode(id.clone())),
        Selection::Edge(edge) => Some(EditMsg::RemoveEdge(edge.clone())),
    }
}

/// The message that carries an editing change to the Builder's state.
fn send(msg: EditMsg) -> Msg {
    Msg::Prompts(PromptsMsg::Edit(msg))
}
