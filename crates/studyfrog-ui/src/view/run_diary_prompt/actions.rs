//! The reflection field and the action buttons of the diary prompt.

use super::*;
use crate::model::ui_language::{LangState, label};

/// The one-line reflection field of the diary prompt, which submits on Enter.
pub(super) fn draw_reflection_input(
    lang: &LangState,
    data: &crate::diary_prompt::RunDiaryPrompt,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let mut note = data.note.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new(label(lang, "diary-prompt-reflection-label")).strong());
        let res = ui.add(
            egui::TextEdit::singleline(&mut note)
                .hint_text(label(lang, "diary-prompt-reflection-hint"))
                .desired_width(ui.available_width() - 8.0),
        );
        let a11y = label(lang, "diary-prompt-reflection-a11y");
        res.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, a11y.as_ref()));
        if res.changed() {
            out.push(Msg::Diary(DiaryMsg::PromptNote(note)));
        }
        if res.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            out.push(Msg::Diary(DiaryMsg::PromptSubmit));
        }
    });
}

/// The row of buttons under the diary prompt: save, more details and skip.
pub(super) fn draw_actions(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let save_text = label(lang, "diary-prompt-save");
        let save_btn = kit::primary_button(ui, save_text.as_ref())
            .on_hover_text(label(lang, "diary-prompt-save-hint"));
        save_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, save_text.as_ref()));
        if save_btn.clicked() {
            out.push(Msg::Diary(DiaryMsg::PromptSubmit));
        }
        ui.add_space(8.0);
        let more_text = label(lang, "diary-prompt-more");
        let more_btn = ui
            .button(more_text.as_ref())
            .on_hover_text(label(lang, "diary-prompt-more-hint"));
        more_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, more_text.as_ref()));
        if more_btn.clicked() {
            out.push(Msg::Diary(DiaryMsg::PromptExpand));
        }
        ui.add_space(8.0);
        let skip_text = label(lang, "diary-prompt-skip");
        let skip_btn = ui
            .button(skip_text.as_ref())
            .on_hover_text(label(lang, "diary-prompt-skip-hint"));
        skip_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, skip_text.as_ref()));
        if skip_btn.clicked() {
            out.push(Msg::Diary(DiaryMsg::PromptSkip));
        }
    });
}
