use super::*;

/// What the Console asks the executor to do: write the transcript, or the job editor's reads and writes.
#[derive(Debug, Clone, PartialEq)]
pub enum ConsoleEffect {
    /// Write the transcript to the vault's log file.
    Export(String),
    /// The scheduled jobs (STORY-0151).
    Jobs(jobs::JobsEffect),
}

/// Entries kept; older ones are dropped.
pub const MAX_ENTRIES: usize = 500;

/// Characters of one answer shown; the rest is cut.
pub const MAX_TEXT: usize = 4000;

/// What an entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A line the user typed.
    Command,
    /// A successful answer.
    Answer,
    /// An error answer.
    Error,
    /// A lifecycle event.
    Event,
    /// What a script printed, and how it ended.
    Script,
    /// Standard output message from a script.
    Stdout,
    /// Diagnostic stderr or error trace from a script.
    Stderr,
}

/// One entry of the transcript.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Seconds on the app's clock when it was made (the console log shows it).
    pub at: f64,
    /// What it is.
    pub kind: EntryKind,
    /// The text shown.
    pub text: String,
}

/// The console's state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConsoleState {
    /// The line being typed.
    pub input: String,
    /// The transcript, oldest first.
    pub entries: Vec<Entry>,
    /// The text the output is filtered by (empty: everything).
    pub search: String,
    /// Lines typed before, oldest first.
    pub history: Vec<String>,
    /// Where Up/Down are in `history`.
    pub history_at: Option<usize>,
    /// Lines to send, taken by the glue each frame.
    pub outbox: Vec<String>,
    /// In-app script development workbench.
    pub studio: crate::script_studio::StudioState,
}

/// What the console is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsoleMsg {
    /// The input changed.
    Edit(String),
    /// Enter: send the line.
    Submit,
    /// Up: the line before.
    Older,
    /// Down: the line after.
    Newer,
    /// Empty the transcript.
    Clear,
    /// A line came back (a JSON answer or event, or plain text).
    Line(String),
    /// ScriptStudio: switch active tab.
    StudioSelectTab(usize),
    /// ScriptStudio: close tab.
    StudioCloseTab(usize),
    /// ScriptStudio: new draft tab.
    StudioNewTab,
    /// ScriptStudio: edit code in active tab.
    StudioEditCode(String),
    /// ScriptStudio: open a script from path.
    StudioOpenScript(std::path::PathBuf),
    /// ScriptStudio: save active tab.
    StudioSaveScript(Option<String>),
    /// ScriptStudio: execute active tab as FrogScript.
    StudioRunScript,
    /// ScriptStudio: set output stream filter.
    StudioSetFilter(crate::script_studio::ConsoleFilter),
    /// ScriptStudio: toggle editor visibility.
    StudioToggleExpanded,
    /// The FrogScript reference panel: show or hide, search, pick a topic.
    Wiki(crate::script_studio::wiki_panel::WikiMsg),
    /// ScriptStudio: refresh script file list.
    StudioRefreshList,
    /// The output search text changed.
    Search(String),
    /// "Jobs" was pressed: open the job editor.
    OpenJobs,
    /// A message of the job editor.
    Jobs(jobs::JobsMsg),
    /// Write the transcript to the vault's log file.
    ExportLog,
    /// The transcript was written to this path, or not.
    Exported(Result<String, String>),
}

/// Appends an entry to the console output, dropping the oldest entries beyond the maximum.
pub(in super::super) fn push(c: &mut ConsoleState, e: Entry) {
    c.entries.push(e);
    let over = c.entries.len().saturating_sub(MAX_ENTRIES);
    c.entries.drain(..over);
}

/// Moves through the command history, older or newer, and fills the input with the entry reached, clearing it past the newest.
pub(in super::super) fn step_history(c: &mut ConsoleState, older: bool) {
    let n = c.history.len();
    let at = match (c.history_at, older) {
        (None, true) if n > 0 => Some(n - 1),
        (Some(i), true) => Some(i.saturating_sub(1)),
        (Some(i), false) if i + 1 < n => Some(i + 1),
        _ => None,
    };
    c.history_at = at;
    c.input = at
        .and_then(|i| c.history.get(i).cloned())
        .unwrap_or_default();
}
