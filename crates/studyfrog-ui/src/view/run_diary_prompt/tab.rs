//! The diary prompt card on the run summary screen: the drawing entry point and the saved card.

use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draw the post-rehearsal diary prompt card on the run summary screen.
pub fn draw(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let prompt_opt = run.diary_prompt.as_ref();
    if let Some(p) = prompt_opt {
        if p.skipped {
            return;
        }
        if p.saved {
            draw_saved_card(lang, ui, out);
            return;
        }
    }
    let data = run
        .diary_prompt
        .clone()
        .unwrap_or_else(|| crate::diary_prompt::prompt_new(state, run));

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(label(lang, "diary-prompt-heading"))
                    .size(crate::typo::size(ui, crate::typo::Tier::Body))
                    .strong(),
            );
            let date_str = format_date(data.date);
            let mins_str = data.study_minutes.to_string();
            let run_str = format_ulid(data.run_uid);
            let mut parts = vec![
                label_args(lang, "diary-prompt-meta-date", &[("date", &date_str)]),
                label_args(
                    lang,
                    "diary-prompt-meta-duration",
                    &[("minutes", &mins_str)],
                ),
                label_args(lang, "diary-prompt-meta-run", &[("run", &run_str)]),
            ];
            if !data.stacks.is_empty() {
                let stacks_str = data.stacks.join(", ");
                parts.push(label_args(
                    lang,
                    "diary-prompt-meta-stack",
                    &[("stacks", &stacks_str)],
                ));
            }
            let count_str = data.items.len().to_string();
            parts.push(label_args(
                lang,
                "diary-prompt-meta-items",
                &[("count", &count_str)],
            ));
            ui.weak(parts.join("  ·  "));
        });
        ui.add_space(2.0);
        draw_scales(state, &data, ui, out);
        ui.add_space(2.0);
        draw_reflection_input(lang, &data, ui, out);
        ui.add_space(4.0);
        draw_actions(lang, ui, out);
    });
}

/// The card shown after the diary entry is saved, with a button to dismiss it.
fn draw_saved_card(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label(lang, "diary-prompt-saved"))
                    .color(p.success)
                    .strong(),
            );
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                let dismiss_text = label(lang, "diary-dismiss");
                let btn = ui
                    .button(dismiss_text.as_ref())
                    .on_hover_text(label(lang, "diary-dismiss-hint"));
                btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, dismiss_text.as_ref()));
                if btn.clicked() {
                    out.push(Msg::Diary(DiaryMsg::PromptSkip));
                }
            });
        });
    });
}
