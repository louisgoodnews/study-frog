//! The context menu of a file row in the folder tree.

use eframe::egui::{self, Role, WidgetInfo};

use crate::folders_types::{FoldersMsg, VisibleRow};
use crate::msg::Msg;
use crate::view::image::placeholder;

/// The context menu of a file row: open, rename, move and delete.
pub(super) fn draw_file_menu(row: &VisibleRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let open = ui
        .button(placeholder("folders-menu-open", &[]))
        .on_hover_text(placeholder("folders-menu-open-hint", &[]));
    open.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            placeholder("folders-menu-open-file-a11y", &[]),
        )
    });
    if open.clicked() {
        out.push(Msg::Folders(FoldersMsg::Open(row.rel_path.clone())));
        ui.close();
    }

    let rename = ui
        .button(placeholder("folders-menu-rename", &[]))
        .on_hover_text(placeholder("folders-menu-rename-hint", &[]));
    rename.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            placeholder("folders-menu-rename-file-a11y", &[]),
        )
    });
    if rename.clicked() {
        out.push(Msg::Folders(FoldersMsg::StartRename(row.rel_path.clone())));
        ui.close();
    }

    let move_to = ui
        .button(placeholder("folders-menu-move-to", &[]))
        .on_hover_text(placeholder("folders-menu-move-to-hint", &[]));
    move_to.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            placeholder("folders-menu-move-file-a11y", &[]),
        )
    });
    if move_to.clicked() {
        out.push(Msg::Folders(FoldersMsg::AskMove(row.rel_path.clone())));
        ui.close();
    }

    let delete = ui
        .button(placeholder("folders-dialog-delete", &[]))
        .on_hover_text(placeholder("folders-menu-delete-hint", &[]));
    delete.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            placeholder("folders-menu-delete-file-a11y", &[]),
        )
    });
    if delete.clicked() {
        out.push(Msg::Folders(FoldersMsg::AskDelete(row.rel_path.clone())));
        ui.close();
    }
}
