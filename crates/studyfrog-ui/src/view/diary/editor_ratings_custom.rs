//! Custom scale rating row component for the diary editor form.

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::diary::RatingValue;

use crate::diary_msg::DiaryMsg;
use crate::diary_types::DiaryEditDraft;
use crate::model::ui_language::{LangState, label_args};
use crate::msg::Msg;
use crate::theme::palette_of;

/// Draws the row of buttons for a custom rating scale, one per value with its label.
pub(super) fn custom_scale_row(
    lang: &LangState,
    scale: &crate::diary_types::CustomScaleDef,
    draft: &DiaryEditDraft,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let current = draft
        .ratings
        .get(&scale.id)
        .and_then(studyfrog_core::diary::rating_int);
    let p = palette_of(ui);

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(&scale.name).strong());
        ui.label(RichText::new(format!("({})", scale.prompt)).color(p.text_weak));
    });

    ui.horizontal(|ui| {
        for val in scale.min..=scale.max {
            let sel = current == Some(val);
            let idx = (val - scale.min) as usize;
            let text = scale
                .labels
                .get(idx)
                .map_or_else(|| format!("{val}"), |l| format!("{val}: {l}"));
            let a11y = label_args(
                lang,
                "diary-rate-custom-a11y",
                &[("name", &scale.name), ("label", &text)],
            );
            let btn = ui.selectable_label(sel, &text);
            btn.widget_info(|| WidgetInfo::labeled(Role::RadioButton, true, &a11y));
            if btn.clicked() {
                let next = if sel {
                    None
                } else {
                    Some(RatingValue::Int(val))
                };
                out.push(Msg::Diary(DiaryMsg::UpdateDraftRating(
                    scale.id.clone(),
                    next,
                )));
            }
        }
    });
}
