//! The library list: the rows of the vault, the columns shown, the sort and what the current stack and search let through. Pure.
use crate::effect::EffectBrowse;
use crate::effect::EffectVault;
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;

use studyfrog_core::query::Order;
use studyfrog_core::query_eval::{Row, run_filtered};
use studyfrog_service::library_rows::LibraryItem;

use crate::effect::Effect;
use crate::state::{Selection, State};

use crate::library_sort::{sorted_by, toggle};

pub use crate::library_columns::{
    COLUMNS, Column, DEFAULT_COLUMNS, cell, column_field, column_label, columns_from_text,
    columns_to_text,
};

/// The list of the library.
#[derive(Debug, Clone, PartialEq)]
pub struct LibraryState {
    /// Every item of the vault, as last loaded.
    pub items: Vec<LibraryItem>,
    /// The rows alone, for the query evaluator.
    pub rows: Vec<Row>,
    /// Counts the loads, so a change of the rows is noticed.
    pub generation: u64,
    /// The columns shown.
    pub columns: Vec<Column>,
    /// How the list is sorted (at most three keys).
    pub sort: Vec<Order>,
    /// The indices into `items` that the stack and the search let through, in order.
    pub shown: Vec<usize>,
    /// What `shown` was made from: the generation, the stack, the search and the sort.
    pub shown_for: Option<(u64, Selection, String, Vec<Order>)>,
    /// How many items the stack lets through before the search.
    pub scope_total: usize,
    /// The list must be loaded again.
    pub stale: bool,
    /// The old overview of stacks is shown instead of the list.
    pub show_overview: bool,
    /// The search bar.
    pub search: crate::library_search::SearchState,
    /// Why the query text is not a query, if so.
    pub query_error: Option<studyfrog_core::query::QueryError>,
    /// The rows ticked.
    pub selected: std::collections::BTreeSet<studyfrog_core::uid::Uid>,
    /// The saved filters of the vault.
    pub filters: Vec<studyfrog_config::filters::SavedFilter>,
    /// Why the filters file is not used.
    pub filters_problem: Option<String>,
    /// The name typed for a filter to save.
    pub filter_name: String,
    /// How to take back the last bulk edit.
    pub undo: Option<studyfrog_service::bulk::Snapshot>,
    /// The question before deleting is shown.
    pub confirm_delete: bool,
    /// Whether the question before assigning keys to the items without one is shown.
    pub confirm_keys: bool,
    /// The tag typed in the bulk bar.
    pub tag_input: String,
    /// The page of the open stack.
    pub stack_view: crate::stack_view_ui::StackViewState,
}

impl Default for LibraryState {
    fn default() -> Self {
        LibraryState {
            items: Vec::new(),
            rows: Vec::new(),
            generation: 0,
            columns: DEFAULT_COLUMNS.to_vec(),
            sort: Vec::new(),
            shown: Vec::new(),
            shown_for: None,
            scope_total: 0,
            stale: true,
            show_overview: false,
            search: Default::default(),
            query_error: None,
            selected: Default::default(),
            filters: Vec::new(),
            filters_problem: None,
            filter_name: String::new(),
            undo: None,
            confirm_delete: false,
            confirm_keys: false,
            tag_input: String::new(),
            stack_view: Default::default(),
        }
    }
}

/// What happened on the library list.
#[derive(Debug, Clone, PartialEq)]
pub enum LibraryMsg {
    /// The rows were read.
    Loaded(Result<Vec<LibraryItem>, String>),
    /// A heading was clicked: sort by it, or add it to the sort with `true`.
    Sort(Column, bool),
    /// Show or hide a column.
    ToggleColumn(Column),
    /// Show the old overview of stacks, or the list.
    Overview(bool),
    /// The search bar.
    Search(crate::library_search::SearchMsg),
    /// The selection, the bulk bar and the saved filters.
    Bulk(crate::library_bulk::BulkMsg),
    /// The page of a stack.
    Stack(crate::stack_view_ui::StackViewMsg),
    /// The import and export dialog.
    Transfer(crate::transfer_ui::TransferMsg),
}

/// Whether this message changes what the list should show, so the rows are read again.
pub fn wants_reload(msg: &crate::msg::Msg) -> bool {
    use crate::msg::Msg;
    matches!(
        msg,
        Msg::Browse(MsgBrowse::ItemsLoaded(_))
            | Msg::Vault(MsgVault::VaultOpened(Ok(_)))
            | Msg::Vault(MsgVault::Navigate(crate::state::Screen::Library))
            | Msg::Browse(MsgBrowse::Created(Ok(_)))
    )
}

/// Handle a library message. The search bar, the stack page and the import and export dialog are
/// called by value and stay here; every other message is applied in place by [`apply`].
pub fn update(state: State, msg: LibraryMsg) -> (State, Vec<Effect>) {
    match msg {
        LibraryMsg::Search(m) => (crate::library_search::update(state, m), Vec::new()),
        LibraryMsg::Stack(m) => crate::stack_view_ui::update(state, m),
        LibraryMsg::Transfer(m) => crate::transfer_ui::update(state, m),
        msg => {
            let mut state = state;
            let fx = apply(&mut state, msg);
            (state, fx)
        }
    }
}

/// Applies a library message to the state and returns its effects.
fn apply(state: &mut State, msg: LibraryMsg) -> Vec<Effect> {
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

fn in_scope(row: &Row, selection: &Selection, stack_title: Option<&str>) -> bool {
    match selection {
        Selection::Stack(folder) => {
            row.stacks.iter().step_by(2).any(|s| s == folder)
                || stack_title.is_some_and(|t| row.also_in.iter().any(|x| x == t))
        }
        Selection::Inbox => row.stacks.is_empty(),
        Selection::Nothing => true,
    }
}

/// What the bar asks for, as one comparable text.
fn search_key(state: &State) -> String {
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
