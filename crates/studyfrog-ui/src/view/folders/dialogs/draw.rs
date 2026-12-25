use super::*;
use crate::model::ui_language::{label, label_args};

#[path = "draw_confirm.rs"]
mod draw_confirm;
pub(in super::super) use draw_confirm::{draw_confirm_delete, draw_confirm_move};

/// Draw popovers and confirmation dialogs.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    draw_new_folder(state, ui, out);
    draw_confirm_move(state, ui, out);
    draw_confirm_delete(state, ui, out);
    draw_move_picker(state, ui, out);
}

/// Draws the New Folder window while it is open, with its name field, the stack mark and the create button.
pub(in super::super) fn draw_new_folder(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(form) = &state.folders.new_folder else {
        return;
    };
    let lang = &state.lang;
    Window::new(label(lang, "folders-dialog-new-title").into_owned())
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label(label_args(
                lang,
                "folders-dialog-create-in",
                &[("parent", &form.parent)],
            ));
            let mut name = form.name.clone();
            let mut is_stack = form.is_stack;

            let field = ui.add(TextEdit::singleline(&mut name));
            field.clone().widget_info(|| {
                WidgetInfo::labeled(
                    Role::TextInput,
                    true,
                    label(lang, "folders-dialog-folder-name-a11y").into_owned(),
                )
            });
            let mark_label = label(lang, "folders-dialog-mark-stack");
            let chk = ui.checkbox(&mut is_stack, mark_label.as_ref());
            chk.clone().widget_info(|| {
                WidgetInfo::labeled(Role::CheckBox, true, mark_label.as_ref().to_owned())
            });

            if field.changed() || chk.changed() {
                out.push(Msg::Folders(FoldersMsg::EditNewFolder(name, is_stack)));
            }

            ui.horizontal(|ui| {
                let create_btn = ui
                    .button(label(lang, "folders-dialog-create").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-create-hint").into_owned());
                create_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-dialog-create-a11y").into_owned(),
                    )
                });
                if create_btn.clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    out.push(Msg::Folders(FoldersMsg::CommitNewFolder));
                }

                let cancel_btn = ui
                    .button(label(lang, "common-cancel").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-cancel-hint").into_owned());
                cancel_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-dialog-cancel-new-a11y").into_owned(),
                    )
                });
                if cancel_btn.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    out.push(Msg::Folders(FoldersMsg::CancelNewFolder));
                }
            });
        });
}
