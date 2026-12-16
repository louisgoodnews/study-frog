//! The reflection field and the action buttons of the diary prompt.

use super::*;

/// The one-line reflection field of the diary prompt, which submits on Enter.
pub(super) fn draw_reflection_input(
    data: &crate::diary_prompt::RunDiaryPrompt,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let mut note = data.note.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Reflection:").strong());
        let res = ui.add(
            egui::TextEdit::singleline(&mut note)
                .hint_text("Quick reflections or takeaways...")
                .desired_width(ui.available_width() - 8.0),
        );
        res.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Reflection"));
        if res.changed() {
            out.push(Msg::Diary(DiaryMsg::PromptNote(note)));
        }
        if res.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            out.push(Msg::Diary(DiaryMsg::PromptSubmit));
        }
    });
}

/// The row of buttons under the diary prompt: save, more details and skip.
pub(super) fn draw_actions(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let save_btn = kit::primary_button(ui, "Save entry (Enter)")
            .on_hover_text("Saves this diary entry (Enter).");
        save_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Save entry (Enter)"));
        if save_btn.clicked() {
            out.push(Msg::Diary(DiaryMsg::PromptSubmit));
        }
        ui.add_space(8.0);
        let more_btn = ui
            .button("More details...")
            .on_hover_text("Shows more details.");
        more_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "More details..."));
        if more_btn.clicked() {
            out.push(Msg::Diary(DiaryMsg::PromptExpand));
        }
        ui.add_space(8.0);
        let skip_btn = ui
            .button("Skip (Esc)")
            .on_hover_text("Ends this step without saving (Esc).");
        skip_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Skip (Esc)"));
        if skip_btn.clicked() {
            out.push(Msg::Diary(DiaryMsg::PromptSkip));
        }
    });
}
