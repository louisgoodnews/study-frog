//! The assistant's questions to the learner: the text, an answer box (up to the turn limit) and a way to stop.

use super::*;
use crate::model::ui_language::{label, label_args};
use crate::prompt_run::{MAX_TURNS, PromptRunMsg, turns};
use crate::view::widgets::text_field;

/// Draws the assistant's questions, the answer box and "Write the file now".
pub(in super::super) fn questions(
    state: &State,
    text: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let run = &state.prompt_run;
    let lang = &state.lang;
    ui.label(RichText::new(label(lang, "agent-ask-heading")).strong());
    text_box(text, ui);
    let left = MAX_TURNS.saturating_sub(turns(run));
    if left > 0 {
        let answer_label = label(lang, "agent-ask-answer-label");
        let placeholder = label(lang, "agent-ask-answer-placeholder");
        if let Some(draft) = text_field(ui, &answer_label, &run.draft, &placeholder, 3) {
            send(out, PromptRunMsg::Draft(draft));
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !run.draft.trim().is_empty(),
                    egui::Button::new(label(lang, "agent-ask-send").into_owned()),
                )
                .on_hover_text(label(lang, "agent-ask-send-hint").into_owned())
                .clicked()
            {
                send(out, PromptRunMsg::Answer);
            }
            let left_text = left.to_string();
            ui.label(label_args(
                lang,
                "agent-ask-answers-left",
                &[("left", left_text.as_str())],
            ));
        });
    }
    if ui
        .button(label(lang, "agent-ask-write-now").into_owned())
        .on_hover_text(label(lang, "agent-ask-write-now-hint").into_owned())
        .clicked()
    {
        send(out, PromptRunMsg::WriteNow);
    }
}
