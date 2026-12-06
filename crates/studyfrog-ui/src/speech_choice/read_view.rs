//! The card's read-aloud control (STORY-0272): a Read aloud button under the English prompt, a Stop button while the text
//! is read, and the line that says why it cannot be used. With the English voice not installed the button is disabled
//! with a message, and the card keeps its text.

use std::time::Duration;

use eframe::egui;
use studyfrog_speech::read_state::{ReadEvent, ReadState, disabled_reason};

use crate::msg::{Msg, MsgRehearsal};
use crate::run_state::RunView;
use crate::speech_choice::read_aloud::is_finished;
use crate::speech_choice::read_exec::voice;

/// Draws the control for the card whose English prompt is `prompt`.
pub fn draw(run: &RunView, prompt: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let voice = voice();
    let reason = disabled_reason(&voice);
    if run.read == ReadState::Playing {
        ui.ctx().request_repaint_after(Duration::from_millis(200));
        if is_finished() {
            out.push(event(ReadEvent::Finished));
        }
    }
    ui.horizontal(|ui| match run.read {
        ReadState::Reading | ReadState::Playing => {
            let hover = "Stops the read-aloud voice now and drops any audio still queued.";
            if ui.button("Stop reading").on_hover_text(hover).clicked() {
                out.push(event(ReadEvent::Stop));
            }
        }
        _ => {
            let enabled = reason.is_none() && !prompt.trim().is_empty();
            let button = egui::Button::new("Read aloud");
            let hover = "Reads the English text aloud on this computer. Nothing is sent or saved.";
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(hover)
                .clicked()
            {
                let start = ReadEvent::Start {
                    text: prompt.to_owned(),
                    voice: voice.clone(),
                };
                out.push(event(start));
            }
        }
    });
    if let Some(message) = reason {
        ui.weak(message);
    }
    if let ReadState::Failed(message) = &run.read {
        ui.colored_label(ui.visuals().error_fg_color, message);
    }
}

/// Wraps a read-aloud event as the message the update routes to the control.
fn event(event: ReadEvent) -> Msg {
    Msg::Rehearsal(MsgRehearsal::ReadAloud(event))
}
