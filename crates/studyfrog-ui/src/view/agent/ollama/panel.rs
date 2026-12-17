//! The panel's frame: the check button, the test outcome and the snapshot, with the message sender.

use super::*;

/// Queues one Ollama panel message.
pub(in crate::view::agent) fn send(out: &mut Vec<Msg>, m: OllamaMsg) {
    out.push(Msg::Agent(AgentMsg::Ollama(m)));
}

/// The whole panel.
pub fn panel(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.agent.ollama;
    kit::group(ui, "Set up a local model", |ui| {
        ui.label(
            RichText::new("Checks this computer and the Ollama service on this computer only. Nothing is downloaded, installed or started until you run a command yourself.")
                .color(palette_of(ui).text_weak),
        );
        ui.add_space(4.0);
        let label = if p.busy {
            "Checking..."
        } else {
            "Check this computer"
        };
        let check = ui.button(label).on_hover_text(
            "Reads this computer's hardware and asks the local Ollama service what it has.",
        );
        if check.clicked() && !p.busy {
            send(out, OllamaMsg::Refresh);
        }
        test_outcome(state, ui);
        match &p.snapshot {
            None => {
                ui.label("Not checked yet.");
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
    if let Some(name) = &state.agent.ollama.testing {
        ui.label(format!("Testing {name} with one short prompt..."));
    }
    match &state.agent.ollama.test {
        Some((name, Ok(text))) => {
            ui.label(RichText::new(format!("Test passed for {name}: {text}")).color(pal.success));
        }
        Some((name, Err(e))) => {
            ui.label(RichText::new(format!("The test of {name} failed: {e}")).color(pal.danger));
        }
        None => {}
    }
}
