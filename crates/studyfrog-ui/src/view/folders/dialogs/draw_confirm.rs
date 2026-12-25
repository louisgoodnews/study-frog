//! Confirmation dialogs for cross-stack folder moves and folder deletion.

use super::*;
use crate::model::ui_language::{label, label_args};

/// Draws the window that asks the user to confirm a move that changes primary stacks, with confirm and cancel buttons.
pub(in super::super::super) fn draw_confirm_move(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(plan) = &state.folders.confirm_move else {
        return;
    };
    let lang = &state.lang;
    Window::new(label(lang, "folders-dialog-confirm-move-title").into_owned())
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            let count = plan.items_changing_primary_stack.to_string();
            let msg = label_args(
                lang,
                "folders-dialog-confirm-move-body",
                &[("count", &count), ("title", &plan.destination_stack_title)],
            );
            ui.label(msg);

            ui.horizontal(|ui| {
                let confirm_btn = ui
                    .button(label(lang, "folders-dialog-confirm-move-btn").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-confirm-move-hint").into_owned());
                confirm_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-dialog-confirm-move-a11y").into_owned(),
                    )
                });
                if confirm_btn.clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    out.push(Msg::Folders(FoldersMsg::ConfirmMove));
                }

                let cancel_btn = ui
                    .button(label(lang, "common-cancel").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-cancel-hint").into_owned());
                cancel_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-dialog-cancel-move-a11y").into_owned(),
                    )
                });
                if cancel_btn.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    out.push(Msg::Folders(FoldersMsg::CancelMove));
                }
            });
        });
}

/// Draws the window that asks the user to confirm deleting a folder and the files in it.
pub(in super::super::super) fn draw_confirm_delete(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(plan) = &state.folders.confirm_delete else {
        return;
    };
    let lang = &state.lang;
    Window::new(label(lang, "folders-dialog-confirm-delete-title").into_owned())
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            let count = plan.files_count.to_string();
            let msg = label_args(
                lang,
                "folders-dialog-confirm-delete-body",
                &[("target", &plan.target), ("count", &count)],
            );
            ui.label(msg);

            ui.horizontal(|ui| {
                let delete_btn = ui
                    .button(label(lang, "folders-dialog-delete").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-delete-hint").into_owned());
                delete_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-dialog-confirm-delete-a11y").into_owned(),
                    )
                });
                if delete_btn.clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    out.push(Msg::Folders(FoldersMsg::ConfirmDelete));
                }

                let cancel_btn = ui
                    .button(label(lang, "common-cancel").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-cancel-hint").into_owned());
                cancel_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-dialog-cancel-delete-a11y").into_owned(),
                    )
                });
                if cancel_btn.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    out.push(Msg::Folders(FoldersMsg::CancelDelete));
                }
            });
        });
}
