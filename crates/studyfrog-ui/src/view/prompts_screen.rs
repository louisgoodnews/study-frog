//! The Prompts screen: the standard prompts for an AI, on a screen of their own. A switch chooses between the Library
//! (the prompts, in one scroll area) and the Builder (a prompt graph on a canvas with a region of its own), DEC-0110 Q6.

use eframe::egui;

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::prompts_ui::{PromptsMsg, PromptsPart};
use crate::state::State;
use crate::view::kit_card::spanning_frame;
use crate::view::{agent_prompts, prompt_builder, prompts_header};

/// The screen: the headline, the Library and Builder switch, then the chosen part.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    prompts_header::headline(ui);
    ui.add_space(8.0);
    switch(state, ui, out);
    ui.add_space(8.0);
    match state.prompts_view.part {
        PromptsPart::Library => library(state, ui, out),
        PromptsPart::Builder => prompt_builder::draw(state, ui, out),
    }
}

/// The Library and Builder choices, as a row of two selectable labels.
fn switch(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let here = state.prompts_view.part;
    let parts = [
        (PromptsPart::Library, "prompts-part-library"),
        (PromptsPart::Builder, "prompts-part-builder"),
    ];
    ui.horizontal(|ui| {
        for (part, key) in parts {
            let text = label(&state.lang, key).into_owned();
            if ui.selectable_label(here == part, text).clicked() {
                out.push(Msg::Prompts(PromptsMsg::Part(part)));
            }
        }
    });
}

/// The Library: the prompts in the screen's one vertical scroll area.
fn library(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            spanning_frame(ui, egui::Frame::new(), |ui| {
                agent_prompts::prompts_tab(state, ui, out)
            });
        });
}
