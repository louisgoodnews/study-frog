//! The context menu of a file row in the folder tree.

use eframe::egui::{self, Role, WidgetInfo};

use crate::folders_types::{FoldersMsg, VisibleRow};
use crate::msg::Msg;

/// The context menu of a file row: open, rename, move and delete.
pub(super) fn draw_file_menu(row: &VisibleRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let open = ui.button("Open").on_hover_text("Opens this file.");
    open.clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Open file"));
    if open.clicked() {
        out.push(Msg::Folders(FoldersMsg::Open(row.rel_path.clone())));
        ui.close();
    }

    let rename = ui
        .button("Rename")
        .on_hover_text("Renames this to a new name you type.");
    rename
        .clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Rename file"));
    if rename.clicked() {
        out.push(Msg::Folders(FoldersMsg::StartRename(row.rel_path.clone())));
        ui.close();
    }

    let move_to = ui
        .button("Move to…")
        .on_hover_text("Moves this to a stack or folder you choose.");
    move_to
        .clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Move file to"));
    if move_to.clicked() {
        out.push(Msg::Folders(FoldersMsg::AskMove(row.rel_path.clone())));
        ui.close();
    }

    let delete = ui
        .button("Delete")
        .on_hover_text("Deletes this file or folder after you confirm.");
    delete
        .clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Delete file"));
    if delete.clicked() {
        out.push(Msg::Folders(FoldersMsg::AskDelete(row.rel_path.clone())));
        ui.close();
    }
}
