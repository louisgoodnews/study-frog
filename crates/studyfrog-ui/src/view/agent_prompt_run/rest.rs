use super::*;

/// Draws the assistant's answer to the prompt run as selectable text.
pub(in crate::view::agent_prompt_run) fn answer(text: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new("The assistant's answer").strong());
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
pub(in crate::view::agent_prompt_run) fn section(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let run = &state.prompt_run;
    ui.label(
        RichText::new("Run a prompt with the assistant")
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .strong(),
    );
    ui.label(RichText::new("Uses the connection chosen on the Connections tab. The file is read here; you see exactly what would be sent and nothing is sent until you press Send.").color(palette_of(ui).text_weak));
    pickers(run, ui, out);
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
        answer(text, ui, out);
    }
}
