use super::*;

/// What the bar asks for, as one comparable text.
pub(in super::super) fn search_key(state: &State) -> String {
    let s = &state.library.search;
    match s.mode {
        crate::library_search::SearchMode::Query => format!("q:{}", s.query),
        crate::library_search::SearchMode::Standard => format!(
            "s:{}|{:?}|{:?}|{:?}",
            state.browser.search.trim(),
            s.kind,
            s.status,
            s.priority
        ),
    }
}

/// Ask for the rows when they are stale and the library is on screen, and work out what to show when its inputs changed.
pub fn sync(state: &mut State, reload: bool) -> Vec<Effect> {
    state.library.stale |= reload;
    let mut effects = Vec::new();
    if state.library.stale && state.vault.is_some() && state.screen == crate::state::Screen::Library
    {
        state.library.stale = false;
        effects.push(Effect::Browse(EffectBrowse::LoadLibrary));
        effects.push(Effect::Library(
            crate::library_bulk::LibraryEffect::LoadFilters,
        ));
    }
    let key = (
        state.library.generation,
        state.browser.selection.clone(),
        search_key(state),
        state.library.sort.clone(),
    );
    if state.library.shown_for.as_ref() != Some(&key) {
        let today = state.wall_ms.div_euclid(86_400_000);
        let selection = key.1.clone();
        let stack_title = match &selection {
            Selection::Stack(folder) => state
                .vault
                .as_ref()
                .and_then(|v| v.overview.stacks.iter().find(|s| s.folder == *folder))
                .map(|s| s.title.as_str()),
            _ => None,
        };
        match crate::library_search::effective(state) {
            Ok(q) => {
                state.library.query_error = None;
                state.library.shown = run_filtered(&q, &state.library.rows, today, &|r| {
                    in_scope(r, &selection, stack_title)
                });
            }
            Err(e) => state.library.query_error = Some(e),
        }
        let scope = state
            .library
            .rows
            .iter()
            .filter(|r| in_scope(r, &selection, stack_title));
        state.library.scope_total = scope.count();
        state.library.shown_for = Some(key);
    }
    effects
}
