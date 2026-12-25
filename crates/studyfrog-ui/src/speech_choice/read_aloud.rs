//! The read-aloud control's glue (STORY-0272): the update that moves the control of the open run, and the audio output
//! the control plays through. The output lives on the UI thread, so it is held in a thread-local slot. The state flow
//! itself is in `studyfrog_speech::read_state`.

use std::cell::RefCell;

use studyfrog_speech::playback::{self, Output};
use studyfrog_speech::read_fault::ReadFault;
use studyfrog_speech::read_state::{ReadCommand, ReadEvent, ReadFailure, ReadState, next};

use crate::effect::Effect;
use crate::model::ui_language::{LangState, label, label_args};
use crate::run_state::AnswerEffect;
use crate::state::State;

thread_local! {
    /// The audio output, opened by the first read on the UI thread and kept while the window is open.
    static OUTPUT: RefCell<Option<Output>> = const { RefCell::new(None) };
}

/// Moves the read-aloud control of the open run for one event and runs the command it needs. The synthesis goes to
/// the worker; playing and stopping happen here, on the thread that holds the output.
pub fn update(state: &mut State, event: ReadEvent) -> Vec<Effect> {
    if matches!(event, ReadEvent::Start { .. }) && super::notice::needed(&state.app) {
        return Vec::new();
    }
    let event = localise(&state.lang, event);
    let Some(run) = state.rehearse.run.as_mut() else {
        return Vec::new();
    };
    let (read, command) = next(&run.read, event);
    run.read = read;
    let mut effects = Vec::new();
    match command {
        Some(ReadCommand::Synthesise(text)) => {
            effects.push(Effect::Answer(AnswerEffect::ReadAloud(text)));
        }
        Some(ReadCommand::Play(clip)) => {
            if let Err(message) = with_output(&state.lang, |out| playback::play(out, &clip)) {
                run.read = ReadState::Failed(message);
            }
        }
        Some(ReadCommand::Stop) => stop_if_open(),
        None => {}
    }
    effects
}

/// True when the clip that was played has reached its end, so the control can return to idle. False when no output
/// is open.
pub fn is_finished() -> bool {
    OUTPUT.with(|cell| cell.borrow().as_ref().is_some_and(playback::is_idle))
}

/// Turns a synthesis fault into its message in the interface language. Keeps the English fallback when no catalogue is built.
fn localise(lang: &LangState, event: ReadEvent) -> ReadEvent {
    match event {
        ReadEvent::Synthesised(Err(ReadFailure::Fault(fault))) => {
            ReadEvent::Synthesised(Err(ReadFailure::Other(fault_text(lang, fault))))
        }
        other => other,
    }
}

/// Formats `fault` in the interface language, or returns its English text when no catalogue is built.
fn fault_text(lang: &LangState, fault: ReadFault) -> String {
    if lang.catalogue.is_none() {
        return fault.english;
    }
    let pairs: Vec<(&str, &str)> = fault.args.iter().map(|(k, v)| (*k, v.as_str())).collect();
    label_args(lang, fault.key, &pairs)
}

/// Runs `f` on the output, opening the default audio device the first time. Fails with a message when there is none.
fn with_output<R>(lang: &LangState, f: impl FnOnce(&Output) -> R) -> Result<R, String> {
    OUTPUT.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            let opened = playback::open_default().map_err(|e| {
                let err = format!("{e:?}");
                label_args(lang, "speech-read-no-audio-error", &[("error", &err)])
            })?;
            *slot = Some(opened);
        }
        slot.as_ref()
            .map(f)
            .ok_or_else(|| label(lang, "speech-read-no-audio").into_owned())
    })
}

/// Stops the current clip if an output is open. Never opens one: stopping with nothing playing does nothing.
fn stop_if_open() {
    OUTPUT.with(|cell| {
        if let Some(out) = cell.borrow().as_ref() {
            playback::stop(out);
        }
    });
}
