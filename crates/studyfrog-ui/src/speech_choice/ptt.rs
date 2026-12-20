//! The push-to-talk button's glue (STORY-0324): the update that moves the button of the open run, and the executor that
//! runs the microphone and the adapter on the worker thread. The state flow itself is in `studyfrog_speech::ptt_state`.

use studyfrog_config::paths::AppPaths;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::session::current_item;
use studyfrog_speech::choice::RECOMMENDED;
use studyfrog_speech::ptt_mic::MicRecorder;
use studyfrog_speech::ptt_perform::perform;
use studyfrog_speech::ptt_state::{Finished, PttCommand, PttEvent, PttState, next};
use studyfrog_speech::ptt_transcriber::SttTranscriber;
use studyfrog_speech::stt_fault::SttFault;
use studyfrog_speech::runtime_layout::stt_paths_at;
use studyfrog_speech::stt_args::{Language, language_of};
use studyfrog_speech::stt_model::SttPaths;

use super::notice;
use super::ptt_level::Measured;
use super::ptt_timer;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::run_state::{AnswerEffect, RunView};
use crate::speech_choice::{chosen_of, in_use};
use crate::state::State;

/// Whether the button can be used: a speech model is present, the chosen one or its fallback (DEC-0035).
pub fn ready(state: &State) -> bool {
    in_use(state).is_some()
}

/// Moves the push-to-talk button of the open run for one event and asks for the command it needs. A transcript
/// replaces the answer field's text. A press is ignored while no speech model is present or the voice notice is not yet
/// acknowledged (DEC-0101 item 7).
pub fn update(state: &mut State, event: PttEvent) -> Vec<Effect> {
    if event == PttEvent::Released {
        ptt_timer::stamp_release();
    }
    if event == PttEvent::Pressed && (!ready(state) || notice::needed(&state.app)) {
        return Vec::new();
    }
    let event = localise(state, event);
    let chosen = chosen_of(&state.app);
    let Some(run) = state.rehearse.run.as_mut() else {
        return Vec::new();
    };
    let language = card_language(run);
    let (speech, command) = next(&run.speech, event.clone(), chosen);
    run.speech = speech;
    if let (PttEvent::Finished(_), PttState::Done { text, .. }) = (&event, &run.speech) {
        run.answer = text.clone();
    }
    command
        .map(|c| Effect::Answer(AnswerEffect::Speech(c, language)))
        .into_iter()
        .collect()
}

/// Turns a transcription fault into its message in the interface language (STORY-0322). Without a catalogue the
/// English text is kept. Other events pass through unchanged.
fn localise(state: &State, event: PttEvent) -> PttEvent {
    match event {
        PttEvent::Finished(Finished::Speech(fault)) => {
            PttEvent::Finished(Finished::Failed(fault_text(state, fault)))
        }
        other => other,
    }
}

/// The message of a fault in the interface language, or its English text when no catalogue is built.
fn fault_text(state: &State, fault: SttFault) -> String {
    if state.lang.catalogue.is_none() {
        return fault.english;
    }
    let pairs: Vec<(&str, &str)> = fault
        .args
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    label_args(&state.lang, fault.key, &pairs)
}

/// The dictation language of the card on screen, from its `language` front-matter value. English when unset.
fn card_language(run: &RunView) -> Language {
    let content = current_item(&run.session).and_then(|uid: Uid| run.content.get(&uid));
    language_of(content.and_then(|c| c.language.as_deref()))
}

/// Runs one push-to-talk command on the worker thread and returns the event it produced.
pub fn run(command: PttCommand, language: Language) -> PttEvent {
    let Some(app) = crate::runtime::paths() else {
        return unavailable(command, "the application folders are not known");
    };
    let chosen = match command {
        PttCommand::Finish(model) => model,
        PttCommand::Start => RECOMMENDED,
    };
    let mut recorder = Measured(MicRecorder {
        wav: app.root.join("cache").join("push-to-talk.wav"),
    });
    let mut transcriber = SttTranscriber {
        paths: stt_paths(&app),
        chosen,
        language,
    };
    let finish = matches!(command, PttCommand::Finish(_));
    let event = perform(command, &mut recorder, &mut transcriber);
    if finish {
        ptt_timer::log_finish(&app.logs, &event);
    }
    event
}

/// Where the recognizer runtime and the models are. Both sit under the models folder, where the setup wizard
/// unpacks the runtime (DEC-0041) and downloads the models (STORY-0321).
pub fn stt_paths(app: &AppPaths) -> SttPaths {
    stt_paths_at(&app.models, cfg!(windows))
}

/// The event for a command that cannot run at all, with the message to show.
fn unavailable(command: PttCommand, message: &str) -> PttEvent {
    match command {
        PttCommand::Start => PttEvent::Started(Err(message.to_owned())),
        PttCommand::Finish(_) => PttEvent::Finished(Finished::Failed(message.to_owned())),
    }
}
