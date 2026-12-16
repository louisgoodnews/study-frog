//! Running the active ScriptStudio tab: the browser items as FrogScript items, and the run over them.

use std::path::Path;

use studyfrog_script::log_stream::LogEntry;
use studyfrog_script::val::{ScriptItem, Val};

use crate::script_studio::{StudioState, active_tab};
use crate::state::State;

/// Convert items currently in browser into FrogScript ScriptItem entities.
pub fn extract_script_items(state: &State) -> Vec<ScriptItem> {
    state
        .browser
        .items
        .iter()
        .map(|row| {
            let p = Path::new(&row.path);
            let stack = p
                .parent()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_default();
            let kind = match row.kind {
                studyfrog_core::plan::ItemKind::Note => "note",
                studyfrog_core::plan::ItemKind::Card => "card",
                studyfrog_core::plan::ItemKind::Question => "question",
            };
            ScriptItem {
                uid: Some(row.uid.0.to_string()),
                title: row.title.clone(),
                prompt: row.title.clone(),
                answer: String::new(),
                stack,
                kind: kind.to_string(),
                tags: Vec::new(),
                familiarity: 0.75,
                difficulty: "normal".to_string(),
                priority: "normal".to_string(),
                due_day: row.due.map(|ms| ms.0 / 86_400_000),
            }
        })
        .collect()
}

/// Execute active tab content through the FrogScript engine.
pub fn execute_studio_script(
    studio: &StudioState,
    state: &State,
) -> (Result<Val, String>, Vec<LogEntry>) {
    let Some(tab) = active_tab(studio) else {
        return (Err("no active tab to execute".to_string()), Vec::new());
    };

    let items = extract_script_items(state);
    let now_ms = state.wall_ms;

    match studyfrog_script::run_frogscript(&tab.content, items, now_ms) {
        Ok((val, logs)) => (Ok(val), logs.entries),
        Err(err) => (Err(err.to_string()), Vec::new()),
    }
}
