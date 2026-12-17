//! Selecting rows of the library, changing them together, undoing that, and the saved filters. Pure.

use crate::effect::Effect;
use crate::library_search::SearchMode;
use crate::state::{Notice, NoticeKind, State, VaultInfo};
use studyfrog_config::filters::SavedFilter;
use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::{BulkDone, BulkEdit, Snapshot};

/// The bulk actions on the library selection.
mod apply;
pub(crate) use apply::apply;

/// What the library asks the worker to do besides reading the rows.
#[derive(Debug, Clone, PartialEq)]
pub enum LibraryEffect {
    /// Read the saved filters.
    LoadFilters,
    /// Save a filter under its name.
    SaveFilter(SavedFilter),
    /// Remove the filter of that name.
    DeleteFilter(String),
    /// Change the items.
    Bulk(Vec<Uid>, BulkEdit),
    /// Put the files of a bulk edit back.
    Undo(Snapshot),
    /// Read the summary of the stack at this folder, for this generation of the list.
    LoadSummary(String, u64),
    /// Browse, preview, import or export.
    Transfer(crate::transfer_ui::TransferJob),
    /// Read the goals of the stack with this folder and uid.
    LoadGoals(String, Uid),
    /// Write the goals of a stack.
    SaveGoals(Uid, String),
    /// Give a stack or item a status.
    SetStatus(Uid, Option<studyfrog_core::status::Status>),
    /// Move a stack to a parent stack folder (or `""` for standalone top-level).
    MoveStack(String, String),
    /// Give every stack and item without a key its key.
    AssignKeys,
    /// Start a practice run of exactly these items (a contrastive drill).
    Drill(Vec<Uid>),
    /// Set the desired retention (thousandths) of the stack at this folder, or of the vault.
    ApplyRetention(Option<String>, u16),
    /// An active-recall workflow (EPIC-035).
    Recall(crate::recall_types::RecallEffect),
}

/// What happened to the selection, the bulk bar or the saved filters.
#[derive(Debug, Clone, PartialEq)]
pub enum BulkMsg {
    /// Select or deselect one row.
    Select(Uid, bool),
    /// Select every row the filter lets through, or none.
    SelectAll(bool),
    /// Change the selected items.
    Apply(BulkEdit),
    /// Show or hide the question before deleting.
    AskDelete(bool),
    /// Change one item, selected or not (the backlog's drag and drop).
    MoveOne(Uid, BulkEdit),
    /// The worker changed the items.
    Done(Result<Box<BulkDone>, String>),
    /// Show or hide the question before assigning keys; `AssignKeys` answers it.
    AskAssignKeys(bool),
    /// Assign keys to every stack and item without one.
    AssignKeys,
    /// Take the last bulk edit back.
    Undo,
    /// The files were put back.
    Undone(Result<Box<VaultInfo>, String>),
    /// The saved filters were read, with the reason if the file cannot be used.
    FiltersLoaded(Result<(Vec<SavedFilter>, Option<String>), String>),
    /// The name field of "save filter" was edited.
    FilterName(String),
    /// The tag field of the bulk bar was edited.
    TagInput(String),
    /// Save the current query under the typed name.
    SaveFilter,
    /// Remove a saved filter.
    DeleteFilter(String),
    /// Use a saved filter.
    OpenFilter(String),
    /// The filter list stored now.
    FiltersSaved(Result<Vec<SavedFilter>, String>),
}

/// Sets the notice shown to the user to the given kind and text.
fn notice(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// Returns the ids of the selected library items.
fn selected(state: &State) -> Vec<Uid> {
    state.library.selected.iter().copied().collect()
}

/// Formats a count of items with the correct singular or plural noun.
fn plural(n: usize) -> String {
    format!("{n} item{}", if n == 1 { "" } else { "s" })
}

/// Stores the result of a bulk library action and reports what it changed.
fn done(state: &mut State, result: Result<Box<BulkDone>, String>) -> Vec<Effect> {
    let lib = &mut state.library;
    (lib.confirm_delete, lib.confirm_keys) = (false, false);
    lib.stale = true;
    match result {
        Ok(d) => {
            let skipped = if d.skipped.is_empty() {
                String::new()
            } else {
                format!(" ({} left alone: {})", d.skipped.len(), d.skipped[0])
            };
            lib.selected.clear();
            lib.undo = Some(d.undo);
            state.vault = Some(d.info);
            notice(
                state,
                NoticeKind::Info,
                format!("Changed {}{skipped}.", plural(d.changed)),
            );
            crate::browse::reload(&state.browser.selection)
        }
        Err(e) => {
            notice(
                state,
                NoticeKind::Error,
                format!("Could not change the items: {e}"),
            );
            Vec::new()
        }
    }
}

/// Loads the saved library filter with the given name into the search fields.
fn open_filter(state: &mut State, name: &str) {
    let found = state
        .library
        .filters
        .iter()
        .find(|f| f.name == name)
        .cloned();
    if let Some(f) = found {
        state.library.search.query = f.query;
        state.library.search.mode = SearchMode::Query;
    }
}

/// Saves the current library search as a named filter, or reports that the name is empty.
fn save_current(state: &mut State) -> Vec<Effect> {
    let name = state.library.filter_name.trim().to_owned();
    let query = match state.library.search.mode {
        SearchMode::Query => state.library.search.query.clone(),
        SearchMode::Standard => {
            let q = crate::library_search::effective(&*state).unwrap_or_default();
            studyfrog_core::query_print::print_query(&q)
        }
    };
    if let Some(why) = studyfrog_config::filters::name_problem(&name) {
        notice(state, NoticeKind::Error, format!("Not saved: {why}."));
        return Vec::new();
    }
    vec![Effect::Library(LibraryEffect::SaveFilter(SavedFilter {
        name,
        query,
    }))]
}

/// Handle a message of the selection, the bulk bar or the saved filters. Every change is applied in
/// place by [`apply`]; the library's other modules take the state by reference, so none stays here.
pub fn update(state: State, msg: BulkMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}

/// Keep the selection to rows that still exist after a load.
pub fn prune_selection(state: &mut State) {
    let lib = &mut state.library;
    let have: std::collections::HashSet<Uid> = lib.items.iter().map(|i| i.uid).collect();
    lib.selected.retain(|u| have.contains(u));
}
