use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the card of the entry's metadata: its title, study minutes and the other fields.
pub(in super::super) fn metadata_section(
    lang: &LangState,
    draft: &DiaryEditDraft,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Grid::new("diary-draft-meta")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label(label(lang, "diary-field-title"));
                let mut title = draft.title.clone();
                let date_str = format_date(draft.date);
                let def_hint = label_args(lang, "diary-default-title-hint", &[("date", &date_str)]);
                let field = ui.add(
                    TextEdit::singleline(&mut title)
                        .hint_text(def_hint)
                        .desired_width(ui.available_width()),
                );
                let title_a11y = label(lang, "diary-field-title-a11y");
                field.widget_info(|| {
                    WidgetInfo::labeled(Role::TextInput, true, title_a11y.as_ref())
                });
                if title != draft.title {
                    diary_msg(out, DiaryMsg::UpdateDraftTitle(title));
                }
                ui.end_row();

                ui.label(label(lang, "diary-field-minutes"));
                let mut mins_str = draft.study_minutes.map_or(String::new(), |m| m.to_string());
                let field = ui.add(
                    TextEdit::singleline(&mut mins_str)
                        .hint_text(label(lang, "diary-field-minutes-hint"))
                        .desired_width(120.0),
                );
                let mins_a11y = label(lang, "diary-field-minutes-a11y");
                field
                    .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, mins_a11y.as_ref()));
                if mins_str != draft.study_minutes.map_or(String::new(), |m| m.to_string()) {
                    let parsed = mins_str.trim().parse::<u32>().ok();
                    diary_msg(out, DiaryMsg::UpdateDraftMinutes(parsed));
                }
                ui.end_row();

                ui.label(label(lang, "diary-field-stacks"));
                let mut stacks = draft.stacks.clone();
                let field = ui.add(
                    TextEdit::singleline(&mut stacks)
                        .hint_text(label(lang, "diary-field-stacks-hint"))
                        .desired_width(ui.available_width()),
                );
                let stacks_a11y = label(lang, "diary-field-stacks-a11y");
                field.widget_info(|| {
                    WidgetInfo::labeled(Role::TextInput, true, stacks_a11y.as_ref())
                });
                if stacks != draft.stacks {
                    diary_msg(out, DiaryMsg::UpdateDraftStacks(stacks));
                }
                ui.end_row();

                ui.label(label(lang, "diary-field-tags"));
                let mut tags = draft.tags.clone();
                let field = ui.add(
                    TextEdit::singleline(&mut tags)
                        .hint_text(label(lang, "diary-field-tags-hint"))
                        .desired_width(ui.available_width()),
                );
                let tags_a11y = label(lang, "diary-field-tags-a11y");
                field
                    .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, tags_a11y.as_ref()));
                if tags != draft.tags {
                    diary_msg(out, DiaryMsg::UpdateDraftTags(tags));
                }
                ui.end_row();
            });
    });
}

/// Draws the Markdown reflection field of the entry and sends each change to its body.
pub(in super::super) fn body_section(
    lang: &LangState,
    draft: &DiaryEditDraft,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    crate::view::kit::section(ui, label(lang, "diary-reflections-section").as_ref());
    let mut body = draft.content.clone();
    let edit = ui.add(
        TextEdit::multiline(&mut body)
            .desired_rows(12)
            .desired_width(ui.available_width())
            .hint_text(label(lang, "diary-reflections-hint")),
    );
    let body_a11y = label(lang, "diary-reflections-a11y");
    edit.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, body_a11y.as_ref()));
    if body != draft.content {
        diary_msg(out, DiaryMsg::UpdateDraftContent(body));
    }
}
