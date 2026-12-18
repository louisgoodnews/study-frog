use super::*;

/// Asynchronous effect for folder operations.
#[derive(Debug, Clone, PartialEq)]
pub enum FolderEffect {
    /// Scan the vault filesystem for files and folders.
    Scan,
    /// Create a new markdown note in a folder.
    CreateNote {
        /// Vault-relative folder.
        folder: String,
        /// Title for the note.
        title: String,
    },
    /// Create a folder on disk, optionally marking it as a stack.
    CreateFolder {
        /// Parent folder.
        parent: String,
        /// Folder name.
        name: String,
        /// Whether to create `_stack.md`.
        is_stack: bool,
    },
    /// Rename a file or folder.
    Rename {
        /// Source path.
        src: String,
        /// New name within parent directory.
        new_name: String,
    },
    /// Plan moving a path to a destination directory.
    PlanMove {
        /// Source path.
        src: String,
        /// Destination folder.
        dst_folder: String,
    },
    /// Execute an approved move plan.
    ExecuteMove(Box<MovePlan>),
    /// Plan deleting a file or folder.
    PlanDelete(String),
    /// Execute an approved delete plan.
    ExecuteDelete(Box<DeletePlan>),
    /// Mark an existing folder as a stack.
    MarkStack(String),
}

/// Messages for user interactions in the Folders view.
#[derive(Debug, Clone, PartialEq)]
pub enum FoldersMsg {
    /// Request a fresh scan of the vault.
    Scan,
    /// File scan arrived from the worker.
    Scanned(Result<Vec<FolderEntry>, String>),
    /// Select an entry by relative path.
    Select(String),
    /// Toggle folder expanded/collapsed.
    ToggleExpand(String),
    /// Expand all folders.
    ExpandAll,
    /// Collapse all folders.
    CollapseAll,
    /// Change sort order.
    SetSort(SortOrder),
    /// Start creating a new note in selected folder.
    StartNewNote,
    /// Open the new folder popover.
    StartNewFolder,
    /// Update fields in the new folder popover.
    EditNewFolder(String, bool),
    /// Submit the new folder creation.
    CommitNewFolder,
    /// Cancel the new folder popover.
    CancelNewFolder,
    /// Start renaming an entry in place.
    StartRename(String),
    /// Update text in inline rename input.
    EditRename(String),
    /// Commit inline rename.
    CommitRename,
    /// Cancel inline rename.
    CancelRename,
    /// Open "Move to..." dialog for an entry.
    AskMove(String),
    /// Change selected destination folder in "Move to..." dialog.
    SetMoveTarget(String),
    /// Submit "Move to..." dialog.
    CommitMove,
    /// Result of planning a move.
    MovePlanReady(Result<MovePlan, String>),
    /// Confirm and execute cross-stack move.
    ConfirmMove,
    /// Cancel cross-stack move.
    CancelMove,
    /// Request deletion of an entry.
    AskDelete(String),
    /// Result of planning deletion.
    DeletePlanReady(Result<DeletePlan, String>),
    /// Confirm and execute deletion.
    ConfirmDelete,
    /// Cancel deletion.
    CancelDelete,
    /// Open a file in its respective editor/viewer.
    Open(String),
    /// Keyboard navigation shortcut.
    KeyAction(FoldersKey),
    /// Operation completed, refresh overview.
    OpDone(Result<studyfrog_service::session::VaultInfo, String>),
    /// Browsing, view-switcher, directory navigation, and filter actions.
    Browse(BrowseMsg),
}
