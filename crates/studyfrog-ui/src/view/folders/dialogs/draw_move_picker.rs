use super::*;
use crate::model::ui_language::{label, label_args};

/// Draws the Move window for the folder being moved, listing the root and every folder outside it as a destination.
pub(in super::super) fn draw_move_picker(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some((src, current_dst)) = &state.folders.move_target else {
        return;
    };
    let lang = &state.lang;
    Window::new(label_args(lang, "folders-move-title", &[("src", src)]))
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label(label(lang, "folders-move-select-dest").into_owned());

            let root_sel = ui.selectable_label(
                current_dst.is_empty(),
                label(lang, "folders-move-root").as_ref(),
            );
            root_sel.clone().widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    label(lang, "folders-move-root-a11y").into_owned(),
                )
            });
            if root_sel.clicked() {
                out.push(Msg::Folders(FoldersMsg::SetMoveTarget(String::new())));
            }

            for entry in &state.folders.entries {
                if entry.is_folder
                    && entry.rel_path != *src
                    && !entry.rel_path.starts_with(&format!("{src}/"))
                {
                    let path_label = format!("/{}", entry.rel_path);
                    let sel = ui.selectable_label(current_dst == &entry.rel_path, &path_label);
                    sel.clone().widget_info(|| {
                        WidgetInfo::labeled(
                            Role::Button,
                            true,
                            label_args(lang, "folders-move-folder-a11y", &[("path", &path_label)]),
                        )
                    });
                    if sel.clicked() {
                        out.push(Msg::Folders(FoldersMsg::SetMoveTarget(
                            entry.rel_path.clone(),
                        )));
                    }
                }
            }

            ui.horizontal(|ui| {
                let move_btn = ui
                    .button(label(lang, "folders-move-btn").as_ref())
                    .on_hover_text(label(lang, "folders-move-btn-hint").into_owned());
                move_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-move-entry-a11y").into_owned(),
                    )
                });
                if move_btn.clicked() {
                    out.push(Msg::Folders(FoldersMsg::CommitMove));
                }

                let cancel_btn = ui
                    .button(label(lang, "common-cancel").as_ref())
                    .on_hover_text(label(lang, "folders-dialog-cancel-hint").into_owned());
                cancel_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        label(lang, "folders-move-cancel-a11y").into_owned(),
                    )
                });
                if cancel_btn.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    out.push(Msg::Folders(FoldersMsg::CancelMove));
                }
            });
        });
}
