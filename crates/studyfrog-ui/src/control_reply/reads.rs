//! The answers that read one thing: the rows of a `query` and the settings of a stack.

use serde_json::{Value, json};

use crate::control_parts::shown_rows;
use crate::control_state::ulid;
use crate::state::State;

use super::MAX_QUERY_ROWS;

/// The answer to `query`: the shown rows, at most [`MAX_QUERY_ROWS`], or the query's error.
pub(super) fn query_result(state: &State, text: &str) -> Result<Value, String> {
    if let Some(e) = &state.library.query_error {
        return Err(format!("query error at column {}: {}", e.column, e.message));
    }
    Ok(json!({
        "query": text,
        "count": state.library.shown.len(),
        "rows": shown_rows(state, MAX_QUERY_ROWS),
    }))
}

/// The answer to `stack settings`: the stack's identity, scheduler and limits, or that no stack has the folder.
pub(super) fn stack_settings(state: &State, folder: &str) -> Result<Value, String> {
    let folder = folder.trim_matches('/');
    let row = state
        .vault
        .as_ref()
        .and_then(|v| v.overview.stacks.iter().find(|s| s.folder == folder))
        .ok_or_else(|| format!("no stack in folder {folder}"))?;
    Ok(json!({
        "uid": ulid(row.uid), "folder": row.folder, "title": row.title,
        "scheduler": row.scheduler.map(|s| format!("{s:?}").to_lowercase()),
        "daily_new_limit": row.daily_new_limit, "daily_review_limit": row.daily_review_limit,
        "subjects": row.subjects,
    }))
}
