use super::*;

/// What a create request produced.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateOutcome {
    /// The vault afterwards.
    pub info: VaultInfo,
    /// The new item.
    pub created: Created,
    /// What could not be added to the board or the calendar.
    pub warnings: Vec<String>,
}

/// Messages of the modals and toasts.
#[derive(Debug, Clone, PartialEq)]
pub enum ModalMsg {
    /// Open the create dialog.
    OpenCreate,
    /// Open the create dialog for stacks, inside the stack that is open.
    OpenCreateStack,
    /// Open the vault dialog.
    OpenVault,
    /// Open the import dialog for the open stack.
    OpenImport,
    /// Start the first-run tour from its card on Home.
    TourStart,
    /// Hide the tour card on Home; the tour stays in Help.
    TourDecline,
    /// Close the open dialog (a Create dialog with something written asks first).
    Close,
    /// Answer the question before closing with 'Keep editing'.
    KeepEditing,
    /// Answer it with 'Discard': close the dialog and lose what was written.
    Discard,
    /// Another kind of item.
    SetKind(NewKind),
    /// The answer type of a question.
    SetAnswerType(crate::view::choice_body::AnswerType),
    /// A field changed.
    Edit(Field, String),
    /// Another parent stack.
    SetParent(Option<String>),
    /// Another referencing stack (optional).
    SetAlsoIn(Option<String>),
    /// "Create another" changed.
    SetAnother(bool),
    /// Choose the priority.
    SetPriority(studyfrog_core::priority::Priority),
    /// Choose the difficulty.
    SetDifficulty(studyfrog_core::event::Difficulty),
    /// A reminder lead time was switched on or off.
    ToggleReminder(u32),
    /// "Create" was activated.
    Submit,
    /// The vault answered.
    Created(Result<Box<CreateOutcome>, String>),
    /// A toast was clicked.
    ToastClicked(usize),
    /// A toast was dismissed.
    ToastDismissed(usize),
    /// Ask to unmark the stack at `folder`.
    AskUnmark(String),
    /// The unmark plan was loaded.
    UnmarkPlanLoaded(Result<Box<studyfrog_service::stack_mark::UnmarkPlan>, String>),
    /// Confirm unmarking the stack at `folder`.
    ConfirmUnmark(String),
    /// Mark an existing normal folder as a stack.
    MarkAsStack(String),
    /// An unmark operation finished.
    Unmarked(
        Result<
            (
                VaultInfo,
                studyfrog_service::bulk::Snapshot,
                studyfrog_service::stack_mark::UnmarkPlan,
            ),
            String,
        >,
    ),
    /// A mark operation finished.
    Marked(Result<(VaultInfo, studyfrog_service::bulk::Snapshot, Created), String>),
    /// Undo a mark or unmark operation.
    UndoMark(studyfrog_service::bulk::Snapshot),
    /// An undo operation finished.
    MarkUndone(Result<VaultInfo, String>),
    /// A normal folder was created.
    CreatedFolder(Result<(VaultInfo, String), String>),
    /// Set whether a folder is a stack folder.
    SetIsStack(bool),
    /// Loaded personalized item-complexity baseline from vault history (EPIC-077).
    ComplexityProfileLoaded(
        Option<studyfrog_report::complexity_baseline::RetentionComplexityProfile>,
    ),
    /// Dismiss the active WIP item-complexity warning for this draft.
    DismissComplexityWarning,
}
