//! Running a standard prompt through the connected assistant with an attached file (TASK-0207). Pure.
//!
//! The steps: choose a prompt and a file, read the file here on this computer, show exactly what would be sent,
//! send it only after the user presses Send, show the answer, import the CSV in it through the import preview and,
//! if the preview finds problems, send the problems back the same way (shown first, sent after Send).

/// Applying prompt-run messages to the state.
mod apply;
mod flow;
mod graph_run;
mod reply;
mod types;

use studyfrog_agent::provider::is_local;

use crate::agent_types::selected_provider;
use crate::effect::Effect;
use crate::state::State;

pub use types::{Attachment, MAX_TURNS, PromptRun, PromptRunMsg, turns};

use apply::apply;
use flow::{answer, failed, prepared, replied, send, write_now};
use reply::{ask_to_fix, import_reply, open_import};

pub use reply::is_question;

/// Handle the run. Opening the import and returning to the agent screen call other modules; every other step
/// is applied in place by [`apply`].
pub fn update(state: &mut State, msg: PromptRunMsg) -> Vec<Effect> {
    match msg {
        PromptRunMsg::Written(Ok(path)) => open_import(state, path),
        PromptRunMsg::AskToFix => ask_to_fix(state),
        other => apply(state, other),
    }
}

/// Whether the connection chosen is on this computer, for the words above Send.
pub fn local(state: &State) -> bool {
    selected_provider(&state.agent).is_some_and(|p| is_local(&p))
}
