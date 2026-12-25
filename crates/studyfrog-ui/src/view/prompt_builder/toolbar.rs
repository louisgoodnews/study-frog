//! The Builder's toolbar (EPIC-095 slice 7): the name box, Save, the list of saved prompts to Open, Rename, the step that
//! discards unsaved changes, and the notice of the last step. Each control sends a `FileMsg`; nothing here touches a file.

use eframe::egui;

use super::file_text::notice_text;
use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::prompt_file::FileMsg;
use crate::state::State;
use crate::view::widgets::text_field;

/// Draws the name box, then the buttons on one line, then the notice of the last step, if any.
pub fn show(ui: &mut egui::Ui, state: &State, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let file = &state.prompt_file;
    let name_label = label(lang, "prompt-file-name-label").into_owned();
    let name_hint = label(lang, "prompt-file-name-hint").into_owned();
    if let Some(name) = text_field(ui, &name_label, &file.name, &name_hint, 1) {
        out.push(send(FileMsg::Name(name)));
    }
    ui.horizontal(|ui| {
        let save = label(lang, "prompt-file-save").into_owned();
        let save_hint = label(lang, "prompt-file-save-hint").into_owned();
        let has_graph = state.prompt_run.graph.is_some();
        if ui.add_enabled(has_graph, egui::Button::new(save)).on_hover_text(save_hint).clicked() {
            out.push(send(FileMsg::Save));
        }
        open_list(ui, lang, &file.list, out);
        let rename = label(lang, "prompt-file-rename").into_owned();
        let rename_hint = label(lang, "prompt-file-rename-hint").into_owned();
        let has_open = file.open.is_some();
        if ui.add_enabled(has_open, egui::Button::new(rename)).on_hover_text(rename_hint).clicked() {
            out.push(send(FileMsg::Rename));
        }
        let export = label(lang, "prompt-file-export").into_owned();
        let export_hint = label(lang, "prompt-file-export-hint").into_owned();
        if ui.add_enabled(has_graph, egui::Button::new(export)).on_hover_text(export_hint).clicked() {
            out.push(send(FileMsg::Export));
        }
        let delete_key = if file.confirm_delete {
            "prompt-file-delete-confirm"
        } else {
            "prompt-file-delete"
        };
        let delete = label(lang, delete_key).into_owned();
        let delete_hint = label(lang, "prompt-file-delete-hint").into_owned();
        if ui.add_enabled(has_open, egui::Button::new(delete)).on_hover_text(delete_hint).clicked() {
            out.push(send(FileMsg::Delete));
        }
        if let Some(name) = &file.confirm {
            let discard = label(lang, "prompt-file-discard").into_owned();
            let hint = label(lang, "prompt-file-unsaved").into_owned();
            if ui.button(discard).on_hover_text(hint).clicked() {
                out.push(send(FileMsg::Open(name.clone())));
            }
        }
    });
    if let Some(notice) = &file.notice {
        ui.label(notice_text(lang, notice));
    }
}

/// The Open list. Opening the list asks for the names again; a name in it opens that prompt.
fn open_list(ui: &mut egui::Ui, lang: &LangState, names: &[String], out: &mut Vec<Msg>) {
    let title = label(lang, "prompt-file-open").into_owned();
    let list = egui::ComboBox::from_id_salt(ui.scope_id().with("prompt_file_open"))
        .selected_text(title)
        .show_ui(ui, |ui| {
            if names.is_empty() {
                ui.label(label(lang, "prompt-file-none").into_owned());
            }
            for name in names {
                if ui.selectable_label(false, name.as_str()).clicked() {
                    out.push(send(FileMsg::Open(name.clone())));
                }
            }
        });
    if list.response.clicked() {
        out.push(send(FileMsg::Refresh));
    }
}

/// The message of a toolbar control.
fn send(m: FileMsg) -> Msg {
    Msg::PromptFile(m)
}
