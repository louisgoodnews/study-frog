use super::*;

/// One request: the caller's id (echoed in the answer) and the command.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// Any JSON value the caller chose; `null` when it gave none.
    pub id: serde_json::Value,
    /// What to do.
    pub cmd: Command,
}

/// Everything the protocol can be asked.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// A snapshot of the state.
    State,
    /// The list of commands, or (with a name) the tooltip of a control.
    Help(Option<String>),
    /// Go to a screen.
    Nav(Screen),
    /// Back in the history.
    Back,
    /// Forward in the history.
    Forward,
    /// Open the vault in this folder.
    VaultOpen(String),
    /// Close the vault.
    VaultClose,
    /// An item operation.
    Item(ItemCmd),
    /// A stack operation.
    Stack(StackCmd),
    /// A step of the rehearsal.
    Rehearse(RehearseCmd),
    /// Run a library query and list the matching items.
    Query(String),
    /// The top-bar search (items and PDFs); with `--focus` the search field takes the keyboard.
    Search(String, bool),
    /// Export the library or a stack.
    Export(ExportArgs),
    /// Import a file, into a stack or where the file says.
    Import {
        /// The file or folder.
        path: String,
        /// The stack folder to import into.
        stack: Option<String>,
        /// Into the vault root (no stack).
        root: bool,
        /// Into a new stack with this name.
        new_stack: Option<String>,
        /// Stop after the Preview pane: the dialog stays open and nothing is imported.
        preview: bool,
    },
    /// Homework: the list, tabs, new items, advancing and ticking.
    Homework(HomeworkCmd),
    /// The trash: the list, restore, delete for good, empty (STORY-0327).
    Trash(TrashCmd),
    /// Appearance: one setting (theme, density, text size, accent), saved.
    Appearance(crate::appearance_ui::AppearanceMsg),
    /// The interface language: a catalogue tag, or `None` to follow the operating system (checked against the catalogue when planned).
    Language(Option<String>),
    /// Set the PDF viewer's find field: the vault-relative file to open first (if any), and the text.
    PdfFind(Option<String>, String),
    /// Calendar: the view, the period, a day's homework, and the reminders due.
    Calendar(calendar::CalendarCmd),
    /// The board: the columns and their cards, one column, a new card.
    Board(board::BoardCmd),
    /// The diary: the entries of a day or range, one entry, a new entry.
    Diary(diary::DiaryCmd),
    /// The reports screen, on this tab (`None`: the tab it shows).
    Reports(Option<crate::explorer_ui::ReportTab>),
    /// Save a picture of the window.
    Screenshot(PathBuf),
    /// The widget tree of the window: the named widgets, find one, click one.
    Ui(ui::UiCmd),
    /// The screens that had only `nav`: achievements, graph, assistant, settings, match, folders, PDF open.
    Screens(screens::ScreenCmd),
    /// The hardware audit of this computer, for the local-model setup (STORY-0206).
    Audit,
    /// The local Ollama service: its status, or the models suggested for this computer.
    Ollama(ollama::OllamaCmd),
    /// The first-run setup wizard: its status, or a move through its steps (STORY-0212).
    Wizard(wizard::WizardCmd),
    /// Read (and maybe follow) the console log.
    Logs(LogsQuery),
    /// Show the log directives in force, or replace them (`log show`, `log set`; DEC-0048).
    Log(crate::control_log::LogCmd),
    /// Stream lifecycle events of these kinds (all when empty) until the connection closes.
    Subscribe(Vec<String>),
    /// The recent notifications.
    Notices,
    /// Dismiss the status-bar notice.
    Dismiss,
    /// Close the open dialog.
    CloseModal,
    /// Do nothing but wait until background work is done.
    Settle,
    /// Stop a headless instance: its run loop ends after the answer (a window refuses it).
    Quit,
}

/// What `item ...` asks for. An item is named by its ULID or its key (`FLASHCARD_12`).
#[derive(Debug, Clone, PartialEq)]
pub enum ItemCmd {
    /// Create a note, card or question.
    Create(NewItemArgs),
    /// Open the item page.
    Open(String),
    /// Change one field and save.
    Edit(String, EditTarget, String),
    /// Delete the item.
    Delete(String),
    /// Give the item a colour, or take it away.
    Color(String, Option<String>),
    /// Move the item into the stack with this folder.
    Move(String, String),
}

/// The fields of a new item.
#[derive(Debug, Clone, PartialEq)]
pub struct NewItemArgs {
    /// Stack, note, card or question.
    pub kind: NewKind,
    /// The title.
    pub title: String,
    /// The body, front, prompt or description.
    pub text: String,
    /// The back or the reference answer.
    pub answer: String,
    /// Tags, comma separated.
    pub tags: String,
    /// The stack folder it goes into.
    pub stack: Option<String>,
    /// For a question: open text, single choice or multiple select (`--answer-type`).
    pub answer_type: crate::view::choice_body::AnswerType,
}
