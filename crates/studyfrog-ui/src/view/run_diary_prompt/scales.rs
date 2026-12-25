//! The scale rows of the diary prompt, one for each primary scale with its 1 to 5 buttons.

use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// The scales shown when the settings name none: focus, energy and satisfaction.
const DEFAULT_PRIMARY: [&str; 3] = ["focus", "energy", "satisfaction"];

/// Draws each primary scale of the diary prompt, from the settings or the defaults.
pub(super) fn draw_scales(
    state: &State,
    data: &crate::diary_prompt::RunDiaryPrompt,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let configured = &state.diary.settings.primary_scales;
    let fallback: Vec<String> = DEFAULT_PRIMARY.iter().map(|&s| s.to_owned()).collect();
    let scales = if configured.is_empty() {
        &fallback
    } else {
        configured
    };
    for scale_id in scales {
        if let Some(info) = standard_scale_info(scale_id) {
            draw_scale_row(&state.lang, info, data, ui, out);
        }
    }
}

/// One scale of the diary prompt: its 1 to 5 buttons and, once rated, its label and a clear button.
fn draw_scale_row(
    lang: &LangState,
    info: &crate::diary_scales::StandardScaleInfo,
    data: &crate::diary_prompt::RunDiaryPrompt,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let current = data.ratings.get(info.id).and_then(rating_standard_score);
    let p = palette_of(ui);
    let scale_name = label(lang, info.name_key);
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{scale_name}:")).strong());
        for level in 1..=5 {
            let sel = current == Some(level);
            let desc = scale_level_tooltip(info.id, level);
            let level_str = level.to_string();
            let a11y = label_args(
                lang,
                "diary-prompt-rate-a11y",
                &[("name", scale_name.as_ref()), ("level", &level_str)],
            );
            let btn = ui
                .selectable_label(sel, format!("{level}"))
                .on_hover_text(&desc);
            btn.widget_info(|| WidgetInfo::labeled(Role::RadioButton, true, &a11y));
            if btn.clicked() {
                let next = if sel {
                    None
                } else {
                    Some(RatingValue::Int(i64::from(level)))
                };
                out.push(Msg::Diary(DiaryMsg::PromptRating(info.id.to_owned(), next)));
            }
        }
        if let Some(lvl) = current {
            if let Some((lbl, _)) = scale_level_label(info.id, lvl) {
                ui.label(RichText::new(format!("— {lbl}")).color(p.accent).strong());
            }
            let clr = ui
                .button(label(lang, "diary-rating-clear"))
                .on_hover_text(label(lang, "diary-rating-clear-hint"));
            let clr_a11y = label(lang, "diary-prompt-clear-a11y");
            clr.widget_info(|| WidgetInfo::labeled(Role::Button, true, clr_a11y.as_ref()));
            if clr.clicked() {
                out.push(Msg::Diary(DiaryMsg::PromptRating(info.id.to_owned(), None)));
            }
        }
    });
}
