//! Rating row components for the diary editor form.

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::diary::{RatingValue, rating_standard_score};

use crate::diary_msg::DiaryMsg;
use crate::diary_scales::{scale_level_label, scale_level_tooltip, standard_scale_info};
use crate::diary_types::DiaryEditDraft;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

#[path = "editor_ratings_custom.rs"]
mod custom;

/// Pushes a diary message onto the output.
fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw the ratings section inside the editor form.
pub fn ratings_section(
    state: &State,
    draft: &DiaryEditDraft,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    crate::view::kit::section(ui, label(lang, "diary-ratings-section").as_ref());
    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for &scale_id in &studyfrog_core::diary::STANDARD_SCALES {
            if !state
                .diary
                .settings
                .visible_scales
                .iter()
                .any(|s| s == scale_id)
            {
                continue;
            }
            if let Some(info) = standard_scale_info(scale_id) {
                standard_scale_row(lang, info, draft, ui, out);
                ui.add_space(8.0);
            }
        }
        for c in &state.diary.settings.custom_scales {
            custom::custom_scale_row(lang, c, draft, ui, out);
            ui.add_space(8.0);
        }
    });
}

/// Draws the row of levels 1 to 5 for a standard rating scale, where choosing the selected level again clears the rating.
fn standard_scale_row(
    lang: &LangState,
    info: &crate::diary_scales::StandardScaleInfo,
    draft: &DiaryEditDraft,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let current = draft.ratings.get(info.id).and_then(rating_standard_score);
    let p = palette_of(ui);
    let scale_name = label(lang, info.name_key);
    let scale_question = label(lang, info.question_key);

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(scale_name.as_ref()).strong());
        ui.label(RichText::new(format!("({scale_question})")).color(p.text_weak));
    });

    ui.horizontal(|ui| {
        for level in 1..=5 {
            let sel = current == Some(level);
            let desc = scale_level_tooltip(info.id, level);
            let a11y = label_args(
                lang,
                "diary-rate-standard-a11y",
                &[("name", scale_name.as_ref()), ("desc", &desc)],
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
                diary_msg(out, DiaryMsg::UpdateDraftRating(info.id.to_owned(), next));
            }
        }

        if let Some(lvl) = current {
            if let Some((lbl, _)) = scale_level_label(info.id, lvl) {
                ui.label(RichText::new(format!("— {lbl}")).color(p.accent).strong());
            }
            let clear_btn = ui
                .button(label(lang, "diary-rating-clear"))
                .on_hover_text(label(lang, "diary-rating-clear-hint"));
            let clear_a11y = label_args(
                lang,
                "diary-rating-clear-a11y",
                &[("name", scale_name.as_ref())],
            );
            clear_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, &clear_a11y));
            if clear_btn.clicked() {
                diary_msg(out, DiaryMsg::UpdateDraftRating(info.id.to_owned(), None));
            }
        }
    });
}
