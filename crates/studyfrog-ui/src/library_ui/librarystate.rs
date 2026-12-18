use super::*;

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
/// called from here; every other message is applied by [`apply`].
pub fn update(state: &mut State, msg: LibraryMsg) -> Vec<Effect> {
    match msg {
        LibraryMsg::Search(m) => {
            crate::library_search::update(state, m);
            Vec::new()
        }
        LibraryMsg::Stack(m) => crate::stack_view_ui::update(state, m),
        LibraryMsg::Transfer(m) => crate::transfer_ui::update(state, m),
        msg => apply(state, msg),
    }
}

/// Tells whether a library row belongs to the selection: a stack by its folder or its also-in title, the inbox when it has no stacks, and every row when nothing is selected.
pub(in super::super) fn in_scope(row: &Row, selection: &Selection, stack_title: Option<&str>) -> bool {
    match selection {
        Selection::Stack(folder) => {
            row.stacks.iter().step_by(2).any(|s| s == folder)
                || stack_title.is_some_and(|t| row.also_in.iter().any(|x| x == t))
        }
        Selection::Inbox => row.stacks.is_empty(),
        Selection::Nothing => true,
    }
}
