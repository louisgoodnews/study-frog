//! Execution bridge and message reducer for ScriptStudio FrogScript workflows.

mod apply;
mod exec;

pub use apply::apply_studio_msg;
pub use exec::{execute_studio_script, extract_script_items};

use crate::console_ui::{Entry, EntryKind};
use crate::state::State;

/// Append one entry to the console, dropping the oldest ones beyond the console's limit.
fn push_entry(state: &mut State, kind: EntryKind, text: impl Into<String>) {
    state.console.entries.push(Entry {
        at: state.now,
        kind,
        text: text.into(),
    });
    let over = state
        .console
        .entries
        .len()
        .saturating_sub(crate::console_ui::MAX_ENTRIES);
    state.console.entries.drain(..over);
}
