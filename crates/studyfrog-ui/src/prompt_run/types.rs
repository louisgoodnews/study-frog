//! The messages and state of a prompt run, and the file it attaches.

use std::collections::BTreeMap;

use studyfrog_agent::provider::{Message, Role};
use studyfrog_core::prompt_graph::PromptGraph;

/// The most answers to the assistant's questions before the run only offers writing the file (DEC-0083).
pub const MAX_TURNS: usize = 5;

/// A file read for the assistant: its name, its text (cut to the limit) and whether it was cut.
pub type Attachment = (String, String, bool);

/// Where the run stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PromptRun {
    /// The prompt chosen (its id).
    pub prompt: Option<&'static str>,
    /// The file to attach.
    pub path: String,
    /// The file as it will be sent.
    pub file: Option<Attachment>,
    /// The conversation as it would be sent now; waiting for Send.
    pub outgoing: Option<Vec<Message>>,
    /// The conversation so far.
    pub convo: Vec<Message>,
    /// The latest answer.
    pub reply: Option<String>,
    /// Waiting for the file or the assistant.
    pub busy: bool,
    /// What went wrong.
    pub error: Option<String>,
    /// The answer being written to the assistant's questions.
    pub draft: String,
    /// The graph to run, when a graph runs instead of a library prompt (EPIC-095 slice 5).
    pub graph: Option<PromptGraph>,
    /// The path of the graph file to load.
    pub graph_path: String,
    /// The branch picked for each condition, by node id: 0 for the first port, 1 for the second.
    pub branches: BTreeMap<String, usize>,
    /// The condition that needs a branch picked, because no file is attached.
    pub branch_ask: Option<String>,
}

impl PromptRun {
    /// How many answers have been sent after the first message.
    pub fn turns(&self) -> usize {
        self.convo
            .iter()
            .filter(|m| matches!(m.role, Role::User))
            .count()
            .saturating_sub(1)
    }
}

/// What the user does in the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptRunMsg {
    /// Use this prompt.
    Choose(&'static str),
    /// The path of the file was edited.
    Path(String),
    /// Choose the file in a dialog.
    Browse,
    /// The dialog answered.
    Browsed(Option<String>),
    /// Read the file and show what would be sent.
    Prepare,
    /// The file was read.
    Read(Result<Attachment, String>),
    /// Send what is shown.
    Send,
    /// Do not send.
    Cancel,
    /// The assistant answered.
    Replied(Result<String, String>),
    /// Import the CSV in the answer through the import preview.
    ImportReply,
    /// The answer's CSV was written to a file: its path.
    Written(Result<String, String>),
    /// Show the import's problems to the assistant, to be sent after Send.
    AskToFix,
    /// The answer box was edited.
    Draft(String),
    /// Show the answer in the draft to the assistant, to be sent after Send.
    Answer,
    /// Show a request to write the file now, to be sent after Send.
    WriteNow,
    /// The graph file's path was edited.
    GraphPath(String),
    /// Read the graph file at the path.
    LoadGraph,
    /// The graph file was read, or it failed.
    GraphLoaded(Result<PromptGraph, String>),
    /// The branch picked for the condition asked for: 0 or 1.
    Branch(usize),
}
