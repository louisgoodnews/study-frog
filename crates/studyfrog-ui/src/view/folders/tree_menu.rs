//! Context menu actions for folders and files.
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;

use eframe::egui::{self, Role, WidgetInfo};

use crate::folders_types::{FoldersMsg, VisibleRow};
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::state::{Screen, Selection};
use crate::view::image::placeholder;

mod file_menu;
use file_menu::draw_file_menu;

/// Draw the context menu for a row.
pub fn draw_menu(row: &VisibleRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if row.is_folder {
        draw_folder_menu(row, ui, out);
    } else {
        draw_file_menu(row, ui, out);
    }
}

/// Draws a menu button with its hover text and accessible label, returning whether it was clicked.
fn item(ui: &mut egui::Ui, label_key: &str, hint_key: &str, a11y_key: &str) -> bool {
    let btn = ui
        .button(placeholder(label_key, &[]))
        .on_hover_text(placeholder(hint_key, &[]));
    btn.clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, placeholder(a11y_key, &[])));
    btn.clicked()
}

/// Draws the context menu of a folder row: new note, new folder, and the convert action for a stack.
fn draw_folder_menu(row: &VisibleRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if item(
        ui,
        "folders-new-note-a11y",
        "folders-new-note-hint",
        "folders-new-note-a11y",
    ) {
        out.push(Msg::Folders(FoldersMsg::Select(row.rel_path.clone())));
        out.push(Msg::Folders(FoldersMsg::StartNewNote));
        ui.close();
    }

    if item(
        ui,
        "folders-new-folder-a11y",
        "folders-new-folder-hint",
        "folders-new-folder-a11y",
    ) {
        out.push(Msg::Folders(FoldersMsg::Select(row.rel_path.clone())));
        out.push(Msg::Folders(FoldersMsg::StartNewFolder));
        ui.close();
    }

    ui.separator();

    if row.is_stack {
        if item(
            ui,
            "folders-menu-unmark-stack",
            "folders-menu-unmark-stack-hint",
            "folders-menu-unmark-stack",
        ) {
            out.push(Msg::Modal(ModalMsg::AskUnmark(row.rel_path.clone())));
            ui.close();
        }
    } else if item(
        ui,
        "folders-menu-mark-stack",
        "folders-menu-mark-stack-hint",
        "folders-menu-mark-stack",
    ) {
        out.push(Msg::Modal(ModalMsg::MarkAsStack(row.rel_path.clone())));
        ui.close();
    }

    if item(
        ui,
        "folders-menu-show-items",
        "folders-menu-show-items-hint",
        "folders-menu-show-items",
    ) {
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Library)));
        out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
            row.rel_path.clone(),
        ))));
        ui.close();
    }

    ui.separator();

    if item(
        ui,
        "folders-menu-rename",
        "folders-menu-rename-hint",
        "folders-menu-rename-folder-a11y",
    ) {
        out.push(Msg::Folders(FoldersMsg::StartRename(row.rel_path.clone())));
        ui.close();
    }

    if item(
        ui,
        "folders-menu-move-to",
        "folders-menu-move-to-hint",
        "folders-menu-move-folder-a11y",
    ) {
        out.push(Msg::Folders(FoldersMsg::AskMove(row.rel_path.clone())));
        ui.close();
    }

    if item(
        ui,
        "folders-dialog-delete",
        "folders-menu-delete-hint",
        "folders-menu-delete-folder-a11y",
    ) {
        out.push(Msg::Folders(FoldersMsg::AskDelete(row.rel_path.clone())));
        ui.close();
    }
}
