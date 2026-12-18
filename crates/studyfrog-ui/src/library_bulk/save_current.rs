use super::*;

/// Saves the current library search as a named filter, or reports that the name is empty.
pub(in super::super) fn save_current(state: &mut State) -> Vec<Effect> {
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
