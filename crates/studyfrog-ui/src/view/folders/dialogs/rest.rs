use super::*;

/// Draws the window that asks the user to confirm deleting a folder and the files in it.
pub(in crate::view::folders::dialogs) fn draw_confirm_delete(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(plan) = &state.folders.confirm_delete else {
        return;
    };
    Window::new("Confirm Deletion")
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            let msg = format!(
                "Delete '{}'? This will delete {} files.",
                plan.target, plan.files_count
            );
            ui.label(msg);

            ui.horizontal(|ui| {
                let delete_btn = ui
                    .button("Delete")
                    .on_hover_text("Deletes it for good, after you confirm.");
                delete_btn
                    .clone()
                    .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Confirm delete"));
                if delete_btn.clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    out.push(Msg::Folders(FoldersMsg::ConfirmDelete));
                }

                let cancel_btn = ui
                    .button("Cancel")
                    .on_hover_text("Closes this without making the change.");
                cancel_btn
                    .clone()
                    .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Cancel delete"));
                if cancel_btn.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    out.push(Msg::Folders(FoldersMsg::CancelDelete));
                }
            });
        });
}

/// Draws the Move window for the folder being moved, listing the root and every folder outside it as a destination.
pub(in crate::view::folders::dialogs) fn draw_move_picker(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some((src, current_dst)) = &state.folders.move_target else {
        return;
    };
    Window::new(format!("Move \"{src}\""))
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label("Select destination folder:");

            let root_sel = ui.selectable_label(current_dst.is_empty(), "/ (root)");
            root_sel
                .clone()
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Destination root folder"));
            if root_sel.clicked() {
                out.push(Msg::Folders(FoldersMsg::SetMoveTarget(String::new())));
            }

            for entry in &state.folders.entries {
                if entry.is_folder
                    && entry.rel_path != *src
                    && !entry.rel_path.starts_with(&format!("{src}/"))
                {
                    let label = format!("/{}", entry.rel_path);
                    let sel = ui.selectable_label(current_dst == &entry.rel_path, &label);
                    sel.clone().widget_info(|| {
                        WidgetInfo::labeled(
                            Role::Button,
                            true,
                            format!("Destination folder {label}"),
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
                    .button("Move")
                    .on_hover_text("Moves this to another place.");
                move_btn
                    .clone()
                    .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Move entry"));
                if move_btn.clicked() {
                    out.push(Msg::Folders(FoldersMsg::CommitMove));
                }

                let cancel_btn = ui
                    .button("Cancel")
                    .on_hover_text("Closes this without making the change.");
                cancel_btn.clone().widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, "Cancel move destination")
                });
                if cancel_btn.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    out.push(Msg::Folders(FoldersMsg::CancelMove));
                }
            });
        });
}
