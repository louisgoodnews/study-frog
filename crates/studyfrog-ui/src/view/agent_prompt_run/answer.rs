use super::*;
use crate::model::ui_language::{LangState, label};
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
pub(in super::super) fn answer(
    lang: &LangState,
    text: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.label(RichText::new(label(lang, "ui-agent-prompt-answer-heading")).strong());
    text_box(text, ui);
    ui.horizontal(|ui| {
        if ui
            .button(label(lang, "ui-agent-prompt-copy-answer").into_owned())
            .on_hover_text(label(lang, "ui-agent-prompt-copy-answer-hint").into_owned())
            .clicked()
        {
            ui.ctx().copy_text(text.to_owned());
        }
        if ui
            .button(label(lang, "ui-agent-prompt-import-answer").into_owned())
            .on_hover_text(label(lang, "ui-agent-prompt-import-answer-hint").into_owned())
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
    let (run, lang) = (&state.prompt_run, &state.lang);
    ui.label(
        RichText::new(label(lang, "ui-agent-prompt-run-heading"))
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .strong(),
    );
    ui.label(
        RichText::new(label(lang, "ui-agent-prompt-run-intro")).color(palette_of(ui).text_weak),
    );
    pickers(lang, run, ui, out);
    super::graph::controls(state, ui, out);
    if let Some(e) = &run.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    if run.busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(label(lang, "ui-agent-prompt-working"));
        });
    }
    if let Some(messages) = &run.outgoing {
        review(state, messages, ui, out);
    } else if let Some(text) = &run.reply {
        if is_question(text) {
            questions(state, text, ui, out);
        } else {
            answer(lang, text, ui, out);
        }
    }
}
