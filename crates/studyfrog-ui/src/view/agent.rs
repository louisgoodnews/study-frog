//! The assistant screen: tabs, the stacks it may read, and the connections.
mod rest;
use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_agent::provider::{PROTOCOLS, default_models, host_of, is_local, protocol_name};

use crate::agent_types::{AgentMsg, AgentTab, ConnForm, FormEdit};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::view::widgets::text_field;
pub(crate) mod ollama;
use crate::view::{agent_wiki, gradient_panel, home_hero, kit};

/// The height of the assistant headline, in points.
const HEADLINE_HEIGHT: f32 = 64.0;

/// Pushes an assistant message onto the output.
fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// The whole screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "assistant draw");
    studyfrog_logging::debug!("assistant shown");
    let a = &state.agent;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            headline(ui);
            ui.add_space(8.0);
            tab_bar(state, ui, out);
            if let Some(e) = &a.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            ui.add_space(8.0);
            kit::column(ui, 860.0, |ui| {
                crate::view::agent_servers::approval(state, ui, out)
            });
            kit::column(ui, 860.0, |ui| match a.tab {
                AgentTab::Chat => crate::view::agent_chat::draw(state, ui, out),
                AgentTab::Connections => connections(state, ui, out),
                AgentTab::Wiki => agent_wiki::wiki(state, ui, out),
                AgentTab::Exam => crate::view::agent_exam::exam(state, ui, out),
                AgentTab::Progress => crate::view::agent_progress::draw(state, ui, out),
                AgentTab::Prompts => crate::view::agent_prompts::moved_link(ui, out),
            });
        });
}

/// The screen title on the gradient panel (EPIC-070).
fn headline(ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        ui.label(
            RichText::new("Assistant")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// The five parts of the screen as buttons on the rail; the selected one carries the rail highlight.
fn tab_bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let current = &state.agent.tab;
    let p = palette_of(ui);
    let s = style_of(&p);
    ui.horizontal(|ui| {
        for (tab, label) in [
            (AgentTab::Chat, "Chat"),
            (AgentTab::Connections, "Connections"),
            (AgentTab::Wiki, "Work the vault"),
            (AgentTab::Exam, "Exam me"),
            (AgentTab::Progress, "My progress"),
            (AgentTab::Prompts, "Prompts"),
        ] {
            let selected = *current == tab;
            let text = if selected { p.accent } else { p.text };
            let fill = if selected { s.rail_active } else { s.rail };
            let button = egui::Button::new(RichText::new(label).color(text)).fill(fill);
            if ui
                .add(button)
                .on_hover_text("Shows this part of the assistant.")
                .clicked()
            {
                send(out, AgentMsg::Tab(tab));
            }
        }
    });
}
