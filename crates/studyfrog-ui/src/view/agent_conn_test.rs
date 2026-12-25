//! The "Test connection" button of one connection and the outcome of its last test.

use eframe::egui::{self, RichText};
use studyfrog_agent::provider::{Provider, is_local};

use crate::agent_conn_test::{TestMsg, result_of};
use crate::agent_types::{AgentMsg, AgentState};
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::theme::palette_of;

/// The test's own line under the connection's actions: the button and the last outcome, wrapped
/// so a long error never widens the card.
pub fn row(lang: &LangState, a: &AgentState, p: &Provider, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        button(lang, a, p, ui, out);
        outcome(lang, a, p, ui);
    });
}

/// The button; a remote connection must be allowed first, as for every request.
fn button(lang: &LangState, a: &AgentState, p: &Provider, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let running = a.conn_tests.running.contains(&p.name);
    let may = is_local(p) || p.allowed;
    let btn_label = if running {
        label(lang, "ui-agent-ollama-testing").into_owned()
    } else {
        label_args(lang, "ui-agent-test-button", &[("name", &p.name)])
    };
    let response = ui
        .add_enabled(may && !running, egui::Button::new(btn_label).small())
        .on_disabled_hover_text(label(lang, "ui-agent-test-disabled-hint").into_owned())
        .on_hover_text(label(lang, "ui-agent-test-hint").into_owned());
    if response.clicked() {
        out.push(Msg::Agent(AgentMsg::Test(TestMsg::Start(p.name.clone()))));
    }
}

/// The outcome of the last test, if any.
fn outcome(lang: &LangState, a: &AgentState, p: &Provider, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    match result_of(&a.conn_tests, &p.name) {
        Some(Ok(text)) => {
            ui.label(
                RichText::new(label_args(lang, "ui-agent-test-works", &[("text", text)]))
                    .color(pal.success),
            );
        }
        Some(Err(e)) => {
            ui.label(
                RichText::new(label_args(lang, "ui-agent-test-failed", &[("error", e)]))
                    .color(pal.danger),
            );
        }
        None => {}
    }
}
