//! The read-aloud control's glue (STORY-0272): the update that moves the control of the open run, and the audio output
//! the control plays through. The output lives on the UI thread, so it is held in a thread-local slot. The state flow
//! itself is in `studyfrog_speech::read_state`.

use std::cell::RefCell;

use studyfrog_speech::playback::{self, Output};
use studyfrog_speech::read_state::{ReadCommand, ReadEvent, ReadState, next};

use crate::effect::Effect;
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
            if let Err(message) = with_output(|out| playback::play(out, &clip)) {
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

/// Runs `f` on the output, opening the default audio device the first time. Fails with a message when there is none.
fn with_output<R>(f: impl FnOnce(&Output) -> R) -> Result<R, String> {
    OUTPUT.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            let opened = playback::open_default()
                .map_err(|e| format!("No audio output is available ({e:?})."))?;
            *slot = Some(opened);
        }
        slot.as_ref()
            .map(f)
            .ok_or_else(|| "No audio output is available.".to_owned())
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
