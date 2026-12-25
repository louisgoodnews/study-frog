//! The card's read-aloud control (STORY-0272, DEC-0045): a Read aloud button under the prompt, a Stop button while the
//! text is read, and the line that says why it cannot be used. Only English items are read; a German or unset language,
//! or a missing English voice, disables the button with a message, and the card keeps its text.

use std::time::Duration;

use eframe::egui;
use studyfrog_speech::read_language::read_aloud_fault;
use studyfrog_speech::read_state::{ReadEvent, ReadState};

use crate::msg::{Msg, MsgRehearsal};
use crate::run_state::{ItemContent, RunView};
use crate::speech_choice::read_aloud::is_finished;
use crate::speech_choice::read_exec::voice;
use crate::view::help::tr;

/// Draws the control for the item `content`: its prompt is read, and its front-matter language decides if it can be.
pub fn draw(run: &RunView, content: &ItemContent, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let prompt = content.prompt.as_str();
    let voice = voice();
    let reason = read_aloud_fault(content.language.as_deref(), &voice);
    if run.read == ReadState::Playing {
        ui.ctx().request_repaint_after(Duration::from_millis(200));
        if is_finished() {
            out.push(event(ReadEvent::Finished));
        }
    }
    ui.horizontal(|ui| match run.read {
        ReadState::Reading | ReadState::Playing => {
            let hover = tr("ui-misc-read-stop-hint");
            if ui
                .button(tr("ui-misc-read-stop"))
                .on_hover_text(hover)
                .clicked()
            {
                out.push(event(ReadEvent::Stop));
            }
        }
        _ => {
            let enabled = reason.is_none() && !prompt.trim().is_empty();
            let button = egui::Button::new(tr("ui-misc-read-start"));
            let hover = tr("ui-misc-read-start-hint");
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
    if let Some(fault) = reason {
        ui.weak(tr(fault.key));
    }
    if let ReadState::Failed(message) = &run.read {
        ui.colored_label(ui.visuals().error_fg_color, message);
    }
}

/// Wraps a read-aloud event as the message the update routes to the control.
fn event(event: ReadEvent) -> Msg {
    Msg::Rehearsal(MsgRehearsal::ReadAloud(event))
}
