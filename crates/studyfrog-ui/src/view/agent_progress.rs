//! The "My progress" tab: a plain-language analysis of the user's own numbers, written by the connected model
//! or copied as a prompt (STORY-0254).

use eframe::egui::{self, RichText};

use crate::agent_types::{AgentMsg, AgentState};
use crate::model::ui_language::label;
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
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;

    ui.label(
        RichText::new(label(lang, "ui-agent-progress-heading"))
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    ui.label(RichText::new(label(lang, "ui-agent-progress-intro")).color(weak));
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        let key = if p.busy {
            "ui-agent-progress-writing"
        } else {
            "ui-agent-progress-explain"
        };
        let clicked = ui
            .add_enabled(!p.busy, egui::Button::new(label(lang, key).into_owned()))
            .on_hover_text(label(lang, "ui-agent-progress-explain-hint").into_owned())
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
            .button(label(lang, "ui-agent-progress-copy-report").into_owned())
            .on_hover_text(label(lang, "ui-agent-progress-copy-report-hint").into_owned())
            .clicked()
        {
            ui.ctx().copy_text(text.clone());
        }
    }
    if let Some(prompt) = &p.prompt {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button(label(lang, "ui-agent-progress-copy-prompt").into_owned())
                .on_hover_text(label(lang, "ui-agent-progress-copy-prompt-hint").into_owned())
                .clicked()
            {
                ui.ctx().copy_text(prompt.clone());
            }
        });
    }
}
