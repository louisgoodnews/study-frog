//! The assistant's questions to the learner: the text, an answer box (up to the turn limit) and a way to stop.

use super::*;
use crate::prompt_run::{MAX_TURNS, PromptRun, PromptRunMsg};
use crate::view::widgets::text_field;

/// Draws the assistant's questions, the answer box and "Write the file now".
pub(in super::super) fn questions(run: &PromptRun, text: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new("The assistant's questions").strong());
    text_box(text, ui);
    let left = MAX_TURNS.saturating_sub(run.turns());
    if left > 0 {
        if let Some(draft) = text_field(ui, "Your answer", &run.draft, "Answer the questions here.", 3) {
            send(out, PromptRunMsg::Draft(draft));
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!run.draft.trim().is_empty(), egui::Button::new("Send answer"))
                .on_hover_text("Shows what will be sent; nothing is sent until you press Send.")
                .clicked()
            {
                send(out, PromptRunMsg::Answer);
            }
            ui.label(format!("{left} answers left."));
        });
    }
    if ui
        .button("Write the file now")
        .on_hover_text("Asks the assistant to write the file with what it has. Shown before it is sent.")
        .clicked()
    {
        send(out, PromptRunMsg::WriteNow);
    }
}
