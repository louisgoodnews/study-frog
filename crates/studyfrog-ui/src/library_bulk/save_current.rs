use super::*;
use crate::model::ui_language::label_args;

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
        let text = label_args(
            &state.lang,
            "library-bulk-filter-not-saved",
            &[("error", &why)],
        );
        notice(state, NoticeKind::Error, text);
        return Vec::new();
    }
    vec![Effect::Library(LibraryEffect::SaveFilter(SavedFilter {
        name,
        query,
    }))]
}

/// Keep the selection to rows that still exist after a load.
pub fn prune_selection(state: &mut State) {
    let lib = &mut state.library;
    let have: std::collections::HashSet<Uid> = lib.items.iter().map(|i| i.uid).collect();
    lib.selected.retain(|u| have.contains(u));
}
