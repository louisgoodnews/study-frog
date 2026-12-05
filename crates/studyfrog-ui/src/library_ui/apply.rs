//! Applying a library message to the state: search, sort, columns and the list's view.

use super::LibraryMsg;
use crate::effect::Effect;
use crate::effect::EffectVault;
use crate::library_columns::{
    COLUMNS, Column, DEFAULT_COLUMNS, cell, column_field, column_label, columns_from_text,
    columns_to_text,
};
use crate::library_sort::{sorted_by, toggle};
use crate::state::State;

/// Applies a library message to the state and returns its effects.
pub(super) fn apply(state: &mut State, msg: LibraryMsg) -> Vec<Effect> {
    match msg {
        LibraryMsg::Loaded(Ok(items)) => {
            state.library.rows = items.iter().map(|i| i.row.clone()).collect();
            state.library.items = items;
            state.library.generation += 1;
            crate::library_bulk::prune_selection(state);
            Vec::new()
        }
        LibraryMsg::Loaded(Err(e)) => {
            state.notice = Some(crate::state::Notice {
                kind: crate::state::NoticeKind::Error,
                text: format!("Could not read the library: {e}"),
            });
            Vec::new()
        }
        LibraryMsg::Sort(c, add) => {
            if let Some(f) = column_field(c) {
                state.library.sort = sorted_by(&state.library.sort, f, add);
            }
            Vec::new()
        }
        LibraryMsg::ToggleColumn(Column::Title) => Vec::new(),
        LibraryMsg::ToggleColumn(c) => {
            state.library.columns = toggle(&state.library.columns, c);
            let app = studyfrog_core::settings::AppSettings {
                library_columns: Some(columns_to_text(&state.library.columns)),
                ..state.app.clone()
            };
            let effects = vec![Effect::Vault(EffectVault::SaveAppSettings(app.clone()))];
            state.app = app;
            effects
        }
        LibraryMsg::Overview(on) => {
            state.library.show_overview = on;
            Vec::new()
        }
        LibraryMsg::Bulk(m) => crate::library_bulk::apply(state, m),
        // The search bar, the stack page and the dialog are handled by `update`.
        LibraryMsg::Search(_) | LibraryMsg::Stack(_) | LibraryMsg::Transfer(_) => Vec::new(),
    }
}
