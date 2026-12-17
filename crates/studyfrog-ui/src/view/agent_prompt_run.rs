//! "Run a prompt with the assistant": choose a prompt and a file, see what will be sent, press Send, read the answer
//! and import it. Nothing is sent before Send, and not to a remote connection that was not allowed.
mod rest;
pub use rest::*;

use eframe::egui::{self, ComboBox, RichText};
use studyfrog_service::prompts::{PROMPTS, prompt_of};

use crate::msg::Msg;
use crate::prompt_run::{PromptRun, PromptRunMsg, local};
use crate::prompts_ui::PromptsMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::widgets::text_field;

/// Pushes a prompt run message onto the output.
fn send(out: &mut Vec<Msg>, m: PromptRunMsg) {
    out.push(Msg::Prompts(PromptsMsg::Run(m)));
}

/// Returns the name of the prompt chosen for the run.
fn chosen(run: &PromptRun) -> String {
    PROMPTS
        .iter()
        .find(|p| Some(p.id) == run.prompt)
        .map_or_else(|| "Choose a prompt".to_owned(), |p| prompt_of(p).title)
}

/// Draws the prompt and model pickers of the prompt run.
fn pickers(run: &PromptRun, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ComboBox::from_label("Prompt")
        .selected_text(chosen(run))
        .show_ui(ui, |ui| {
            for source in PROMPTS {
                let p = prompt_of(source);
                if ui
                    .selectable_label(run.prompt == Some(source.id), p.title)
                    .on_hover_text("Chooses this prompt to run with the assistant.")
                    .clicked()
                {
                    send(out, PromptRunMsg::Choose(source.id));
                }
            }
        });
    if let Some(text) = text_field(ui, "File to attach", &run.path, "/path/to/notes.txt", 1) {
        send(out, PromptRunMsg::Path(text));
    }
    ui.horizontal(|ui| {
        if ui
            .button("Choose file…")
            .on_hover_text("Opens a dialog to pick a file.")
            .clicked()
        {
            send(out, PromptRunMsg::Browse);
        }
        if ui
            .add_enabled(!run.busy, egui::Button::new("Show what will be sent"))
            .on_hover_text("Shows the text that would be sent before you send it.")
            .clicked()
        {
            send(out, PromptRunMsg::Prepare);
        }
    });
}

/// Draws the review of the prompt run: the input, the chosen prompt and the answer.
fn review(
    state: &State,
    messages: &[studyfrog_agent::provider::Message],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let name = state
        .agent
        .selected
        .clone()
        .unwrap_or_else(|| "no connection".to_owned());
    let chars: usize = messages.iter().map(|m| m.content.chars().count()).sum();
    let place = if local(state) {
        "on this computer"
    } else {
        "to a provider over the network"
    };
    let cut = state.prompt_run.file.as_ref().is_some_and(|f| f.2);
    ui.label(format!(
        "This will be sent to {name} ({place}): {chars} characters{}.",
        if cut { ", the file cut to fit" } else { "" }
    ));
    egui::CollapsingHeader::new("Show the text that will be sent")
        .id_salt("prompt-outgoing")
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for m in messages {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&m.content)
                                    .monospace()
                                    .size(crate::typo::size(ui, crate::typo::Tier::Caption)),
                            )
                            .wrap(),
                        );
                    }
                });
        });
    ui.horizontal(|ui| {
        if ui
            .button("Send")
            .on_hover_text("Sends the message to the assistant.")
            .clicked()
        {
            send(out, PromptRunMsg::Send);
        }
        if ui
            .button("Don't send")
            .on_hover_text("Keeps the message here without sending it.")
            .clicked()
        {
            send(out, PromptRunMsg::Cancel);
        }
    });
}
