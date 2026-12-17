//! The two working parts of the assistant screen: proposals for the vault and exams.
mod rest;
use rest::*;

use crate::msg::MsgVault;

use eframe::egui::{self, RichText};
use studyfrog_agent::provider::{host_of, is_local};

use crate::agent_types::{AgentMsg, AgentState, Pending, selected_provider};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

/// Pushes an assistant message onto the output.
pub(super) fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// Which model is in use, and the stacks it may read.
pub(super) fn scope(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.agent;
    let weak = palette_of(ui).text_weak;
    match selected_provider(a) {
        Some(p) => ui.label(RichText::new(format!("Using {} ({})", p.name, p.model)).color(weak)),
        None => ui.colored_label(
            ui.visuals().error_fg_color,
            "No connection chosen: add one on the Connections tab.",
        ),
    };
    ui.label("Stacks the assistant may read");
    if let Some(v) = &state.vault {
        for s in &v.overview.stacks {
            let mut on = a.folders.contains(&s.folder);
            if ui
                .checkbox(&mut on, format!("Stack: {}", s.title))
                .changed()
            {
                send(out, AgentMsg::Folder(s.folder.clone(), on));
            }
        }
    }
}

/// Draws a spinner with a waiting note while the assistant is busy.
pub(super) fn busy(a: &AgentState, ui: &mut egui::Ui) {
    if a.busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Waiting for the model…");
        });
    }
}

/// Work the vault: choose stacks, say what to do, review the proposal.
pub fn wiki(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.agent;
    scope(state, ui, out);
    pdf_scope(state, ui, out);
    help_scope(state, ui, out);
    if let Some(t) = text_field(ui, "What should the assistant do?", &a.instruction, "", 3) {
        send(out, AgentMsg::Instruction(t));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!a.busy, egui::Button::new("Ask the assistant"))
            .on_hover_text("Asks the assistant about this.")
            .clicked()
        {
            send(out, AgentMsg::PrepareWiki);
        }
        busy(a, ui);
    });
    if let Some(p) = &a.pending {
        pending(state, p, ui, out);
    }
    if let Some(r) = &a.reviewing {
        review(r, ui, out);
    }
    crate::view::agent_staged::staged(state, ui, out);
    if let Some(done) = &a.applied {
        ui.label(format!(
            "Applied: {} created, {} updated.",
            done.created, done.updated
        ));
        for f in &done.failed {
            ui.colored_label(ui.visuals().error_fg_color, f);
        }
    }
}
