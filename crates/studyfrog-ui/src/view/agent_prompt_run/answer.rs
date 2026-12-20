use super::*;
use crate::prompt_run::is_question;

/// Draws the text of an answer as selectable monospace text, in a box that scrolls.
pub(in super::super) fn text_box(text: &str, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical()
        .id_salt("prompt-answer")
        .max_height(260.0)
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .monospace()
                        .size(crate::typo::size(ui, crate::typo::Tier::Caption)),
                )
                .wrap(),
            );
        });
}

/// Draws the assistant's answer to the prompt run as selectable text.
pub(in super::super) fn answer(text: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new("The assistant's answer").strong());
    text_box(text, ui);
    ui.horizontal(|ui| {
        if ui
            .button("Copy the answer")
            .on_hover_text("Copies the answer to the clipboard.")
            .clicked()
        {
            ui.ctx().copy_text(text.to_owned());
        }
        if ui
            .button("Import this answer…")
            .on_hover_text("Shows a preview first; nothing is written yet.")
            .clicked()
        {
            send(out, PromptRunMsg::ImportReply);
        }
    });
}

/// The section under the list of prompts.
pub fn run(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        section(state, ui, out);
    });
}

/// Draws the prompt run section of the agent view.
pub(in super::super) fn section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let run = &state.prompt_run;
    ui.label(
        RichText::new("Run a prompt with the assistant")
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .strong(),
    );
    ui.label(RichText::new("Uses the connection chosen on the Connections tab. The file is read here; you see exactly what would be sent and nothing is sent until you press Send.").color(palette_of(ui).text_weak));
    pickers(run, ui, out);
    super::graph::controls(state, ui, out);
    if let Some(e) = &run.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    if run.busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Working…");
        });
    }
    if let Some(messages) = &run.outgoing {
        review(state, messages, ui, out);
    } else if let Some(text) = &run.reply {
        if is_question(text) {
            questions(state, text, ui, out);
        } else {
            answer(text, ui, out);
        }
    }
}
