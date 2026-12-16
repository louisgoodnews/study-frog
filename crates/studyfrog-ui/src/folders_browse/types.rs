//! The Folders view's types: the view modes, the sortable columns and the browse messages.

/// Presentation mode of the Folders file manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FoldersViewMode {
    /// Nautilus-style responsive icon grid.
    #[default]
    Grid,
    /// Nautilus/Thunar-style detailed sortable table.
    List,
    /// Classic indented folder tree.
    Tree,
}

/// Sortable column in the Detailed List view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    /// File or folder name.
    Name,
    /// Entry kind/type.
    Kind,
    /// File size or folder child count.
    Size,
    /// Modification timestamp.
    Modified,
}

/// Browsing, navigation, view-switcher and filtering messages for the Folders view.
#[derive(Debug, Clone, PartialEq)]
pub enum BrowseMsg {
    /// Switch between Grid, List, and Tree views.
    SetViewMode(FoldersViewMode),
    /// Enter a directory (`""` = vault root), recording history.
    OpenDir(String),
    /// Navigate back in folder history.
    NavBack,
    /// Navigate forward in folder history.
    NavForward,
    /// Navigate to parent folder.
    NavUp,
    /// Update inline filter text.
    SetFilter(String),
    /// Toggle folders-first ordering.
    ToggleFoldersFirst,
    /// Toggle star/bookmark on an entry path.
    ToggleStar(String),
    /// Toggle showing only starred entries.
    ToggleStarredOnly,
    /// Click a Detailed List column header to sort or reverse direction.
    ToggleSortColumn(SortColumn),
}
