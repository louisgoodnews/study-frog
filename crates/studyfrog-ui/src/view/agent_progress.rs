//! The "My progress" tab: a plain-language analysis of the user's own numbers, written by the connected model
//! or copied as a prompt (STORY-0254).

use eframe::egui::{self, RichText};

use crate::agent_types::{AgentMsg, AgentState};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::preview;

/// Pushes an agent message onto the output.
fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// The whole tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a: &AgentState = &state.agent;
    let p = &a.progress;
    let weak = palette_of(ui).text_weak;

    ui.label(
        RichText::new("Your progress, in plain language")
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    ui.label(
        RichText::new(
            "A plain-language look at your reviews, retention, workload and weak spots, built only from your own vault's numbers.",
        )
        .color(weak),
    );
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        let label = if p.busy {
            "Writing…"
        } else {
            "Explain my progress"
        };
        let clicked = ui
            .add_enabled(!p.busy, egui::Button::new(label))
            .on_hover_text("Reads your numbers and writes a plain-language report.")
            .clicked();
        if clicked {
            send(out, AgentMsg::ProgressRequest);
        }
        if p.busy {
            ui.spinner();
        }
    });

    if let Some(e) = &p.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    if let Some(n) = &p.notice {
        ui.label(RichText::new(n).color(weak));
    }
    if let Some(text) = &p.report {
        ui.add_space(8.0);
        preview::draw_blocks(ui, &p.blocks, out);
        if ui
            .button("Copy the report")
            .on_hover_text("Copies the report to the clipboard.")
            .clicked()
        {
            ui.ctx().copy_text(text.clone());
        }
    }
    if let Some(prompt) = &p.prompt {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button("Copy the prompt")
                .on_hover_text("Copies the grounded prompt, to paste into any AI chat.")
                .clicked()
            {
                ui.ctx().copy_text(prompt.clone());
            }
        });
    }
}
