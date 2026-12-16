//! The messages and state of a prompt run, and the file it attaches.

use studyfrog_agent::provider::Message;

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
}
