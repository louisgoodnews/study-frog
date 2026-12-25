//! The card's answer field, its push-to-talk button and the submit button (STORY-0324). Hold the button to speak,
//! release it to transcribe; the transcript goes into the field, and the line under the button names the model in use.

use eframe::egui;
use studyfrog_rehearsal::input::Action;
use studyfrog_speech::choice_text::{in_use_key, name_key, no_model_key};
use studyfrog_speech::ptt_state::{PttEvent, PttState};

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::{Msg, MsgRehearsal};
use crate::run_state::RunView;
use crate::view::kit;
use crate::view::widgets::text_field;

/// The answer field, the push-to-talk button with what it last did, then the submit button.
pub(super) fn draw(
    run: &RunView,
    lang: &LangState,
    ready: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let field_label = label(lang, "speech-answer-label");
    let placeholder = label(lang, "speech-answer-placeholder");
    if let Some(text) = text_field(ui, &field_label, &run.answer, &placeholder, 3) {
        out.push(Msg::Rehearsal(MsgRehearsal::AnswerEdited(text)));
    }
    push_to_talk(run, lang, ready, ui, out);
    speech_line(&run.speech, lang, ui);
    let answered = !run.answer.trim().is_empty();
    let submit = label(lang, "speech-answer-submit");
    let submit_hint = label(lang, "speech-answer-submit-hint");
    if ui
        .add_enabled_ui(answered, |ui| {
            kit::primary_button(ui, &submit).on_hover_text(submit_hint)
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
fn push_to_talk(
    run: &RunView,
    lang: &LangState,
    ready: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let enabled = ready && run.speech != PttState::Transcribing;
    let id = ui.scope_id().with("push-to-talk-held");
    let was_held = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let response = ui
        .add_enabled(
            enabled,
            egui::Button::new(label(lang, "speech-ptt-hold-button")),
        )
        .on_hover_text(label(lang, "speech-ptt-hold-hint"));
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
        ui.weak(label(lang, no_model_key()));
    }
}

/// What the button last did: the recording, the transcription, the model in use, or why it failed.
fn speech_line(state: &PttState, lang: &LangState, ui: &mut egui::Ui) {
    match state {
        PttState::Idle => {}
        PttState::Recording => {
            ui.label(label(lang, "speech-ptt-recording"));
        }
        PttState::Transcribing => {
            ui.weak(label(lang, "speech-ptt-transcribing"));
        }
        PttState::Done {
            model, fallback, ..
        } => {
            let name = label(lang, name_key(*model));
            let status = label_args(lang, in_use_key(*fallback), &[("model", &name)]);
            ui.weak(label_args(
                lang,
                "speech-ptt-transcribed",
                &[("status", &status)],
            ));
        }
        PttState::TooShort => {
            ui.weak(label(lang, "speech-ptt-too-short"));
        }
        PttState::Failed(message) => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                label_args(lang, "speech-ptt-failed", &[("message", message)]),
            );
        }
    }
}
