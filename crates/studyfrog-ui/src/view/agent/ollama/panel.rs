//! The panel's frame: the check button, the test outcome and the snapshot, with the message sender.

use super::*;
use crate::model::ui_language::{label, label_args};

/// Queues one Ollama panel message.
pub(in crate::view::agent) fn send(out: &mut Vec<Msg>, m: OllamaMsg) {
    out.push(Msg::Agent(AgentMsg::Ollama(m)));
}

/// The whole panel.
pub fn panel(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.agent.ollama;
    let lang = &state.lang;
    kit::group(ui, &label(lang, "ui-agent-ollama-panel-title"), |ui| {
        ui.label(
            RichText::new(label(lang, "ui-agent-ollama-panel-intro"))
                .color(palette_of(ui).text_weak),
        );
        ui.add_space(4.0);
        let btn_key = if p.busy {
            "ui-agent-ollama-checking"
        } else {
            "ui-agent-ollama-check"
        };
        let check = ui
            .button(label(lang, btn_key).into_owned())
            .on_hover_text(label(lang, "ui-agent-ollama-check-hint").into_owned());
        if check.clicked() && !p.busy {
            send(out, OllamaMsg::Refresh);
        }
        test_outcome(state, ui);
        match &p.snapshot {
            None => {
                ui.label(label(lang, "ui-agent-ollama-not-checked"));
            }
            Some(snap) => show(state, snap, ui, out),
        }
        if let Some(e) = &p.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
    });
}

/// The line that shows a model test in progress, or its result.
fn test_outcome(state: &State, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let lang = &state.lang;
    if let Some(name) = &state.agent.ollama.testing {
        ui.label(label_args(
            lang,
            "ui-agent-ollama-testing-prompt",
            &[("name", name)],
        ));
    }
    match &state.agent.ollama.test {
        Some((name, Ok(text))) => {
            ui.label(
                RichText::new(label_args(
                    lang,
                    "ui-agent-ollama-test-passed",
                    &[("name", name), ("text", text)],
                ))
                .color(pal.success),
            );
        }
        Some((name, Err(e))) => {
            ui.label(
                RichText::new(label_args(
                    lang,
                    "ui-agent-ollama-test-failed",
                    &[("name", name), ("error", e)],
                ))
                .color(pal.danger),
            );
        }
        None => {}
    }
}
