use super::*;

/// File manager sorting order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortOrder {
    /// Alphabetical (A to Z).
    #[default]
    NameAsc,
    /// Reverse alphabetical (Z to A).
    NameDesc,
    /// Modified time (newest first).
    MtimeDesc,
    /// Modified time (oldest first).
    MtimeAsc,
    /// Entry kind (A to Z).
    KindAsc,
    /// Entry kind (Z to A).
    KindDesc,
    /// Size or child count (largest first).
    SizeDesc,
    /// Size or child count (smallest first).
    SizeAsc,
}

/// The kind of entry in the vault tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    /// A directory.
    Folder,
    /// A markdown note or card.
    Markdown,
    /// A PDF document.
    Pdf,
    /// An image asset (.png, .jpg, etc.).
    Image,
    /// Another recognized attachment.
    Other(String),
}

/// A scanned or derived filesystem entry in the vault.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderEntry {
    /// Vault-relative path with `/` separators.
    pub rel_path: String,
    /// File or folder name.
    pub name: String,
    /// Whether this entry is a folder.
    pub is_folder: bool,
    /// Whether this folder contains a `_stack.md`.
    pub is_stack: bool,
    /// Parent folder relative path (`""` for root entries).
    pub parent: String,
    /// Nesting depth (0 for root entries).
    pub depth: usize,
    /// Entry kind.
    pub kind: EntryKind,
    /// Modification time in nanoseconds since Unix epoch.
    pub mtime_ns: i64,
    /// File size in bytes (0 for folders).
    pub size_bytes: u64,
}

/// A row rendered in the virtualized tree view.
#[derive(Debug, Clone, PartialEq)]
pub struct VisibleRow {
    /// Vault-relative path.
    pub rel_path: String,
    /// Display name (extensions like `.md` stripped for markdown notes).
    pub display_name: String,
    /// Whether this row is a folder.
    pub is_folder: bool,
    /// Whether this is a stack folder.
    pub is_stack: bool,
    /// Nesting depth for indentation.
    pub depth: usize,
    /// Entry kind.
    pub kind: EntryKind,
    /// Whether the folder is currently expanded.
    pub expanded: bool,
}

/// Complete state of the Folders file explorer view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FoldersState {
    /// All discovered files and folders.
    pub entries: Vec<FolderEntry>,
    /// Set of expanded folder paths.
    pub expanded: BTreeSet<String>,
    /// Path of currently selected entry, if any.
    pub selected: Option<String>,
    /// Active sort order.
    pub sort: SortOrder,
    /// Target path and new name when renaming in place: `(path, text)`.
    pub renaming: Option<(String, String)>,
    /// State of the new-folder popover, if open.
    pub new_folder: Option<NewFolderForm>,
    /// Target for the "Move to..." picker: `(source_path, selected_destination)`.
    pub move_target: Option<(String, String)>,
    /// Pending cross-stack move awaiting confirmation.
    pub confirm_move: Option<Box<MovePlan>>,
    /// Pending delete awaiting confirmation.
    pub confirm_delete: Option<Box<DeletePlan>>,
    /// Active presentation mode (Grid, List, or Tree).
    pub view_mode: FoldersViewMode,
    /// Current directory shown in Grid/List modes (`""` = vault root).
    pub current_dir: String,
    /// Directory navigation back stack.
    pub nav_back: Vec<String>,
    /// Directory navigation forward stack.
    pub nav_forward: Vec<String>,
    /// Inline filter string.
    pub filter: String,
    /// When `false` (default), folders sort before files; when `true`, mixed.
    pub folders_mixed: bool,
    /// Starred / bookmarked vault-relative paths.
    pub starred: BTreeSet<String>,
    /// When `true`, show only starred entries.
    pub show_starred_only: bool,
}
