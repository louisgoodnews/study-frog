use super::*;
use crate::model::ui_language::{label, label_args};

#[path = "metadata_section.rs"]
mod meta;

/// Pushes a diary message onto the output.
pub(in super::super) fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw the diary editor form for `state.diary.active_entry`.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(draft) = &state.diary.active_entry else {
        return;
    };
    let lang = &state.lang;
    let date_str = format_date(draft.date);

    ui.horizontal(|ui| {
        let key = if draft.uid.is_some() {
            "diary-editor-edit-title"
        } else {
            "diary-editor-new-title"
        };
        ui.heading(label_args(lang, key, &[("date", &date_str)]));
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let cancel_btn = ui
                .button(label(lang, "diary-cancel"))
                .on_hover_text(label(lang, "diary-cancel-hint"));
            let cancel_a11y = label(lang, "diary-cancel-a11y");
            cancel_btn
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, cancel_a11y.as_ref()));
            if cancel_btn.clicked() {
                diary_msg(out, DiaryMsg::CloseEditor);
            }

            let save_btn =
                crate::view::kit::primary_button(ui, label(lang, "diary-save-entry").as_ref())
                    .on_hover_text(label(lang, "diary-save-entry-hint"));
            let save_a11y = label(lang, "diary-save-entry-a11y");
            save_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, save_a11y.as_ref()));
            if save_btn.clicked() {
                diary_msg(out, DiaryMsg::SaveDraft);
            }
        });
    });

    ui.separator();
    ui.add_space(8.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            meta::metadata_section(lang, draft, ui, out);
            ui.add_space(16.0);
            ratings_section(state, draft, ui, out);
            ui.add_space(16.0);
            meta::body_section(lang, draft, ui, out);
            ui.add_space(16.0);
            bottom_actions(lang, draft, state.diary.delete_pending, ui, out);
        });
}
