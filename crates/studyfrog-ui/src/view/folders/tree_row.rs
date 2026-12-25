//! Individual tree row rendering for Folders view.

use eframe::egui::{self, Key, Role, TextEdit, WidgetInfo};

use crate::folders_types::{FoldersMsg, VisibleRow};
use crate::model::ui_language::label_args;
use crate::msg::Msg;
use crate::state::State;

#[path = "tree_row_parts.rs"]
mod tree_row_parts;
use self::tree_row_parts::{draw_badge, draw_chevron, draw_indents};

/// Draw one row of the tree.
pub fn draw_row(state: &State, row: &VisibleRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let selected = state.folders.selected.as_deref() == Some(&row.rel_path);
    let renaming = state.folders.renaming.as_ref().map(|(p, _)| p.as_str()) == Some(&row.rel_path);
    let lang = &state.lang;

    let (_, dropped) = ui.dnd_drop_zone::<String, ()>(egui::Frame::new(), |ui| {
        ui.horizontal(|ui| {
            draw_indents(row.depth, ui);

            if row.is_folder {
                draw_chevron(lang, row, ui, out);
            } else {
                ui.add_space(16.0);
            }

            draw_badge(lang, row, ui);

            if renaming {
                draw_rename_field(state, row, ui, out);
            } else {
                draw_label(row, selected, ui, out);
            }
        });
    });

    if let Some(src_path) = dropped
        && row.is_folder
        && src_path.as_str() != row.rel_path.as_str()
    {
        out.push(Msg::Folders(FoldersMsg::AskMove((*src_path).clone())));
        out.push(Msg::Folders(FoldersMsg::SetMoveTarget(
            row.rel_path.clone(),
        )));
        out.push(Msg::Folders(FoldersMsg::CommitMove));
    }
}

/// Draws the text field that renames a row, sending edits, committing on Enter and cancelling on Escape.
fn draw_rename_field(state: &State, row: &VisibleRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mut text = state
        .folders
        .renaming
        .as_ref()
        .map_or(String::new(), |(_, t)| t.clone());
    let r = ui.add(TextEdit::singleline(&mut text));
    r.clone().widget_info(|| {
        let a11y = label_args(
            &state.lang,
            "folders-tree-rename-a11y",
            &[("name", &row.display_name)],
        );
        WidgetInfo::labeled(Role::TextInput, true, a11y)
    });
    if r.changed() {
        out.push(Msg::Folders(FoldersMsg::EditRename(text)));
    }
    if ui.input(|i| i.key_pressed(Key::Enter)) {
        out.push(Msg::Folders(FoldersMsg::CommitRename));
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        out.push(Msg::Folders(FoldersMsg::CancelRename));
    }
}

/// Draws the selectable label of a row: a click selects it, a double click opens it, and it has a context menu.
fn draw_label(row: &VisibleRow, selected: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let resp = ui.selectable_label(selected, &row.display_name);
    resp.clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, row.display_name.clone()));

    if resp.clicked() {
        out.push(Msg::Folders(FoldersMsg::Select(row.rel_path.clone())));
    }
    if resp.double_clicked() {
        out.push(Msg::Folders(FoldersMsg::Open(row.rel_path.clone())));
    }

    resp.context_menu(|ui| {
        super::tree_menu::draw_menu(row, ui, out);
    });
}
