use super::*;
use crate::model::ui_language::{LangState, label};

/// Draws the Save entry and Cancel buttons under the diary editor.
pub(in super::super) fn bottom_actions(
    lang: &LangState,
    draft: &DiaryEditDraft,
    pending: Option<Uid>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        let save_btn =
            crate::view::kit::primary_button(ui, label(lang, "diary-save-entry").as_ref())
                .on_hover_text(label(lang, "diary-save-entry-hint"));
        let save_a11y = label(lang, "diary-save-entry-a11y");
        save_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, save_a11y.as_ref()));
        if save_btn.clicked() {
            diary_msg(out, DiaryMsg::SaveDraft);
        }

        let cancel_btn = ui
            .button(label(lang, "diary-cancel"))
            .on_hover_text(label(lang, "diary-cancel-hint"));
        let cancel_a11y = label(lang, "diary-cancel-a11y");
        cancel_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, cancel_a11y.as_ref()));
        if cancel_btn.clicked() {
            diary_msg(out, DiaryMsg::CloseEditor);
        }

        if let Some(uid) = draft.uid {
            ui.add_space(16.0);
            let open_btn = ui
                .button(label(lang, "diary-open-md-editor"))
                .on_hover_text(label(lang, "diary-open-in-editor-hint"));
            let open_a11y = label(lang, "diary-open-md-editor-a11y");
            open_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, open_a11y.as_ref()));
            if open_btn.clicked() {
                out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
            }

            if pending == Some(uid) {
                ui.label(RichText::new(label(lang, "diary-delete-confirm-ask")).strong());
                let yes = crate::view::kit::primary_button(
                    ui,
                    label(lang, "diary-delete-confirm").as_ref(),
                )
                .on_hover_text(label(lang, "diary-delete-confirm-hint"));
                let yes_a11y = label(lang, "diary-delete-confirm-a11y");
                yes.widget_info(|| WidgetInfo::labeled(Role::Button, true, yes_a11y.as_ref()));
                if yes.clicked() {
                    diary_msg(out, DiaryMsg::DeleteEntry(uid));
                }
                let keep = ui
                    .button(label(lang, "diary-delete-keep"))
                    .on_hover_text(label(lang, "diary-delete-keep-hint"));
                if keep.clicked() {
                    diary_msg(out, DiaryMsg::KeepEntry);
                }
            } else {
                let del_btn = ui
                    .button(label(lang, "diary-delete-entry"))
                    .on_hover_text(label(lang, "diary-delete-entry-hint"));
                let del_a11y = label(lang, "diary-delete-entry-a11y");
                del_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, del_a11y.as_ref()));
                if del_btn.clicked() {
                    diary_msg(out, DiaryMsg::AskDeleteEntry(uid));
                }
            }
        }
    });
}
