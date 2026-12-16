//! The answers of `pdf open` and `stack delete`, which report whether the action took effect. Pure.

use serde_json::{Value, json};

use crate::control_reply::pdf::pdf_json;
use crate::state::State;

/// `pdf open` answers the viewer, or the reason the file did not open.
pub(super) fn pdf_opened(state: &State) -> Result<Value, String> {
    match state.pdf.as_ref().and_then(|v| v.error.clone()) {
        Some(why) => Err(format!("the PDF did not open: {why}")),
        None => Ok(pdf_json(state)),
    }
}

/// `stack delete` answers with the folder when the stack is gone, else why it is still there.
pub fn stack_deleted(state: &State, folder: &str) -> Result<Value, String> {
    let folder = folder.trim_matches('/');
    let still = state
        .vault
        .as_ref()
        .is_some_and(|v| v.overview.stacks.iter().any(|s| s.folder == folder));
    if still {
        return Err(format!(
            "stack {folder} was not deleted (it is still there)"
        ));
    }
    Ok(json!({"deleted": folder}))
}
