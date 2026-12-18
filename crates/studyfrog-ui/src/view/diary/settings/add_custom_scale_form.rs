use super::*;

/// Draws the form that adds a custom scale.
pub(in super::super) fn add_custom_scale_form(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(egui::RichText::new("Add custom scale").strong());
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
            ui.label("ID:");
            let f_id = ui.add(TextEdit::singleline(&mut draft.id).hint_text("e.g. caffeine"));
            f_id.widget_info(|| {
                WidgetInfo::labeled(Role::TextInput, true, "Custom scale identifier")
            });
            ui.end_row();

            ui.label("Name:");
            let f_name =
                ui.add(TextEdit::singleline(&mut draft.name).hint_text("e.g. Caffeine intake"));
            f_name.widget_info(|| {
                WidgetInfo::labeled(Role::TextInput, true, "Custom scale display name")
            });
            ui.end_row();

            ui.label("Prompt:");
            let f_prompt =
                ui.add(TextEdit::singleline(&mut draft.prompt).hint_text("Question asked"));
            f_prompt.widget_info(|| {
                WidgetInfo::labeled(Role::TextInput, true, "Custom scale question prompt")
            });
            ui.end_row();
        });

    ui.add_space(6.0);
    let can_add = !draft.id.trim().is_empty() && !draft.name.trim().is_empty();
    ui.add_enabled_ui(can_add, |ui| {
        let add_btn = ui
            .button("+ Add scale")
            .on_hover_text("Adds a rating scale.");
        add_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Add custom scale"));
        if add_btn.clicked() {
            diary_msg(out, DiaryMsg::AddCustomScale(draft));
        }
    });
}
