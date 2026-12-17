use super::*;

/// Draws the Markdown reflection field of the entry and sends each change to its body.
pub(in crate::view::diary::editor) fn body_section(
    draft: &DiaryEditDraft,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    crate::view::kit::section(ui, "Reflections & takeaways (Markdown)");
    let mut body = draft.content.clone();
    let edit = ui.add(
        TextEdit::multiline(&mut body)
            .desired_rows(12)
            .desired_width(ui.available_width())
            .hint_text("What went well? What was challenging? What will you do next time?"),
    );
    edit.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Diary reflection body"));
    if body != draft.content {
        diary_msg(out, DiaryMsg::UpdateDraftContent(body));
    }
}

/// Draws the Save entry and Cancel buttons under the diary editor.
pub(in crate::view::diary::editor) fn bottom_actions(
    draft: &DiaryEditDraft,
    pending: Option<Uid>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        let save_btn = crate::view::kit::primary_button(ui, "Save entry")
            .on_hover_text("Saves this diary entry.");
        save_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Save diary entry"));
        if save_btn.clicked() {
            diary_msg(out, DiaryMsg::SaveDraft);
        }

        let cancel_btn = ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.");
        cancel_btn
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Cancel editing diary entry"));
        if cancel_btn.clicked() {
            diary_msg(out, DiaryMsg::CloseEditor);
        }

        if let Some(uid) = draft.uid {
            ui.add_space(16.0);
            let open_btn = ui
                .button("Open in Markdown editor")
                .on_hover_text("Opens this in the Markdown editor.");
            open_btn.widget_info(|| {
                WidgetInfo::labeled(Role::Button, true, "Open in full Markdown editor")
            });
            if open_btn.clicked() {
                out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
            }

            if pending == Some(uid) {
                ui.label(RichText::new("Delete this entry? It cannot be undone.").strong());
                let yes = crate::view::kit::primary_button(ui, "Delete it")
                    .on_hover_text("Deletes this diary entry for good.");
                yes.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Confirm delete"));
                if yes.clicked() {
                    diary_msg(out, DiaryMsg::DeleteEntry(uid));
                }
                let keep = ui
                    .button("Keep it")
                    .on_hover_text("Keeps this diary entry.");
                if keep.clicked() {
                    diary_msg(out, DiaryMsg::KeepEntry);
                }
            } else {
                let del_btn = ui
                    .button("Delete entry")
                    .on_hover_text("Asks you to confirm before this diary entry is deleted.");
                del_btn
                    .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Delete diary entry"));
                if del_btn.clicked() {
                    diary_msg(out, DiaryMsg::AskDeleteEntry(uid));
                }
            }
        }
    });
}
