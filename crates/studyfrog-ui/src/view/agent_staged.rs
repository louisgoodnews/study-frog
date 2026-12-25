//! The proposals AI clients staged over MCP and the changes they made that can be undone
//! (STORY-0119), on the assistant's "Work the vault" tab.

use eframe::egui::{self, RichText};

use crate::agent_mcp_types::McpMsg;
use crate::agent_types::AgentMsg;
use crate::model::ui_language::{label as tr, label_args as tr_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// Pushes an MCP message, wrapped as an agent message, onto the output.
fn send(out: &mut Vec<Msg>, m: McpMsg) {
    out.push(Msg::Agent(AgentMsg::Mcp(m)));
}

/// Both lists; nothing when both are empty.
pub fn staged(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (m, lang) = (&state.agent.mcp, &state.lang);
    let weak = palette_of(ui).text_weak;
    if !m.staged.is_empty() {
        kit::section(ui, &tr(lang, "ui-agent-staged-proposals"));
        ui.label(RichText::new(tr(lang, "ui-agent-staged-proposals-intro")).color(weak));
    }
    for s in &m.staged {
        let p = &s.proposal;
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&p.summary).strong());
                kit::pill(ui, &p.tool, weak);
                let ch = tr_args(
                    lang,
                    "ui-agent-staged-changes",
                    &[("count", &p.changes.len().to_string())],
                );
                ui.label(RichText::new(ch).color(weak));
            });
            for why in &s.rejected {
                ui.label(RichText::new(why).color(weak));
            }
            ui.horizontal(|ui| {
                let under_review = m.reviewing.as_deref() == Some(p.id.as_str());
                let rev = tr_args(lang, "ui-agent-staged-review", &[("summary", &p.summary)]);
                if ui
                    .add_enabled(!under_review, egui::Button::new(rev))
                    .on_hover_text(tr(lang, "ui-agent-staged-review-hint").into_owned())
                    .clicked()
                {
                    send(out, McpMsg::Review(p.id.clone()));
                }
                let dis = tr_args(lang, "ui-agent-staged-discard", &[("summary", &p.summary)]);
                if ui
                    .button(dis)
                    .on_hover_text(tr(lang, "ui-agent-staged-discard-hint").into_owned())
                    .clicked()
                {
                    send(out, McpMsg::Discard(p.id.clone()));
                }
            });
        });
    }
    if !m.undo.is_empty() {
        kit::section(ui, &tr(lang, "ui-agent-staged-changes-heading"));
    }
    for (id, item_label, _) in &m.undo {
        ui.horizontal(|ui| {
            ui.label(item_label);
            if ui
                .small_button(tr_args(
                    lang,
                    "ui-agent-staged-undo",
                    &[("label", item_label)],
                ))
                .on_hover_text(tr(lang, "ui-agent-staged-undo-hint").into_owned())
                .clicked()
            {
                send(out, McpMsg::Undo(id.clone()));
            }
        });
    }
}
