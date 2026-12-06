//! The card's answer field, its push-to-talk button and the submit button (STORY-0324). Hold the button to speak,
//! release it to transcribe; the transcript goes into the field, and the line under the button names the model in use.

use eframe::egui;
use studyfrog_rehearsal::input::Action;
use studyfrog_speech::choice_text::{in_use_message, no_model_message};
use studyfrog_speech::ptt_state::{PttEvent, PttState};

use crate::msg::{Msg, MsgRehearsal};
use crate::run_state::RunView;
use crate::view::kit;
use crate::view::widgets::text_field;

/// The answer field, the push-to-talk button with what it last did, then the submit button.
pub(super) fn draw(run: &RunView, ready: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(text) = text_field(ui, "Your answer", &run.answer, "type your answer", 3) {
        out.push(Msg::Rehearsal(MsgRehearsal::AnswerEdited(text)));
    }
    push_to_talk(run, ready, ui, out);
    speech_line(&run.speech, ui);
    let answered = !run.answer.trim().is_empty();
    if ui
        .add_enabled_ui(answered, |ui| {
            kit::primary_button(ui, "Submit answer").on_hover_text("Checks your typed answer.")
        })
        .inner
        .clicked()
    {
        super::super::act(out, Action::SubmitAnswer(run.answer.clone()));
    }
    ui.add_space(4.0);
}

/// The push-to-talk button. Held down it sends a press; let go, a release. It is disabled while the recording is
/// transcribed, and when no speech model is present, which the line beside it says.
fn push_to_talk(run: &RunView, ready: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let enabled = ready && run.speech != PttState::Transcribing;
    let id = ui.scope_id().with("push-to-talk-held");
    let was_held = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let response = ui
        .add_enabled(enabled, egui::Button::new("Hold to speak"))
        .on_hover_text("Hold the button and speak your answer; release it to transcribe.");
    let held = enabled && response.is_pointer_button_down_on();
    if held != was_held {
        let event = if held {
            PttEvent::Pressed
        } else {
            PttEvent::Released
        };
        out.push(Msg::Rehearsal(MsgRehearsal::Speech(event)));
    }
    ui.data_mut(|d| d.insert_temp(id, held));
    if !ready {
        ui.weak(no_model_message());
    }
}

/// What the button last did: the recording, the transcription, the model in use, or why it failed.
fn speech_line(state: &PttState, ui: &mut egui::Ui) {
    match state {
        PttState::Idle => {}
        PttState::Recording => {
            ui.label("Recording. Release the button to transcribe.");
        }
        PttState::Transcribing => {
            ui.weak("Transcribing your answer.");
        }
        PttState::Done {
            model, fallback, ..
        } => {
            ui.weak(format!(
                "Transcribed. {}",
                in_use_message(*model, *fallback)
            ));
        }
        PttState::TooShort => {
            ui.weak("The recording was too short, so nothing was transcribed.");
        }
        PttState::Failed(message) => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Speech failed: {message}"),
            );
        }
    }
}
