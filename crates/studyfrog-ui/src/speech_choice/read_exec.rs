//! The read-aloud executor's glue (STORY-0272): runs one synthesis on the worker thread through the release and the
//! English voice, and reports whether the voice is installed. Nothing is written to the vault or kept after a read:
//! the runner removes its file, and the work folder is under the application's cache.

use studyfrog_speech::model::ModelState;
use studyfrog_speech::read_fault::no_folders_fault;
use studyfrog_speech::read_paths::{read_paths, voice_state};
use studyfrog_speech::read_state::{ReadEvent, ReadFailure, failure_of};
use studyfrog_speech::runner::synthesise;

use crate::view::help::tr;

/// Synthesises `text` and returns the event the control receives.
pub fn run(text: &str) -> ReadEvent {
    let Some(app) = crate::runtime::paths() else {
        return ReadEvent::Synthesised(Err(ReadFailure::Fault(no_folders_fault())));
    };
    let work = app.root.join("cache").join("read-aloud");
    let paths = read_paths(&app.models, work, cfg!(windows));
    ReadEvent::Synthesised(synthesise(&paths, text).map_err(|e| failure_of(&e)))
}

/// Whether the English voice is installed under the models folder. Four file checks, run on each draw of the control.
pub fn voice() -> ModelState {
    match crate::runtime::paths() {
        Some(app) => voice_state(&app.models),
        None => ModelState::Missing(tr("speech-read-models-folder")),
    }
}
