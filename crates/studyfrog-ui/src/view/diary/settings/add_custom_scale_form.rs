use super::*;
use crate::model::ui_language::label;

/// Draws the form that adds a custom scale.
pub(in super::super) fn add_custom_scale_form(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let heading = label(lang, "diary-custom-add-heading");
    ui.label(egui::RichText::new(heading.as_ref()).strong());
    let mut draft = state
        .diary
        .custom_scale_draft
        .clone()
        .unwrap_or_else(|| CustomScaleDef {
            id: String::new(),
            name: String::new(),
            prompt: String::new(),
            min: 1,
            max: 5,
            labels: Vec::new(),
        });

    egui::Grid::new("add-custom-scale-grid")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(label(lang, "diary-custom-id-label"));
            let f_id = ui.add(
                TextEdit::singleline(&mut draft.id).hint_text(label(lang, "diary-custom-id-hint")),
            );
            let id_a11y = label(lang, "diary-custom-id-a11y");
            f_id.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, id_a11y.as_ref()));
            ui.end_row();

            ui.label(label(lang, "diary-custom-name-label"));
            let f_name = ui.add(
                TextEdit::singleline(&mut draft.name)
                    .hint_text(label(lang, "diary-custom-name-hint")),
            );
            let name_a11y = label(lang, "diary-custom-name-a11y");
            f_name.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name_a11y.as_ref()));
            ui.end_row();

            ui.label(label(lang, "diary-custom-prompt-label"));
            let f_prompt = ui.add(
                TextEdit::singleline(&mut draft.prompt)
                    .hint_text(label(lang, "diary-custom-prompt-hint")),
            );
            let prompt_a11y = label(lang, "diary-custom-prompt-a11y");
            f_prompt
                .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, prompt_a11y.as_ref()));
            ui.end_row();
        });

    ui.add_space(6.0);
    let can_add = !draft.id.trim().is_empty() && !draft.name.trim().is_empty();
    ui.add_enabled_ui(can_add, |ui| {
        let add_btn = ui
            .button(label(lang, "diary-custom-add-btn"))
            .on_hover_text(label(lang, "diary-custom-add-btn-hint"));
        add_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, heading.as_ref()));
        if add_btn.clicked() {
            diary_msg(out, DiaryMsg::AddCustomScale(draft));
        }
    });
}
