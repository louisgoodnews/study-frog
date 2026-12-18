use super::*;

/// Messages of the assistant screen.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentMsg {
    /// The connections were read.
    Loaded(Connections),
    /// Another part of the screen.
    Tab(AgentTab),
    /// Use this connection.
    Select(String),
    /// A stack may be read or not.
    Folder(String, bool),
    /// A field of the new-connection form.
    Form(FormEdit),
    /// Save the new connection.
    AddConnection,
    /// Test a connection, or its outcome.
    Test(crate::agent_conn_test::TestMsg),
    /// The local-model setup (STORY-0206).
    Ollama(crate::agent_types::ollama::OllamaMsg),
    /// Remove a connection and its key.
    RemoveConnection(String),
    /// Allow or forbid sending vault text to a remote connection.
    Allow(String, bool),
    /// The connections changed (saved or removed).
    Saved(Result<Connections, String>),
    /// The instruction for the wiki changed.
    Instruction(String),
    /// Read these pages of a PDF as well (path, first, last; 0-based).
    UsePdfPages(String, usize, usize),
    /// Do not read PDF pages.
    ClearPdfPages,
    /// Read the user's help pages as well, or not.
    UseHelpPages(bool),
    /// Look at what a wiki request would send.
    PrepareWiki,
    /// That is ready: what would be sent.
    WikiPrepared(Result<Box<WikiContext>, String>),
    /// Send it.
    SendWiki,
    /// The model answered with a proposal.
    WikiReplied(Result<Box<Proposal>, String>),
    /// Accept or reject one change.
    Accept(usize, bool),
    /// Apply the accepted changes.
    ApplyProposal,
    /// The changes were applied; carries the refreshed vault.
    ProposalApplied(Result<Box<(Applied, VaultInfo)>, String>),
    /// Drop the pending request or the proposal.
    Discard,
    /// How many exam questions changed.
    ExamCount(String),
    /// Start an exam.
    StartExam,
    /// The questions were chosen.
    ExamPrepared(Result<Vec<ExamItem>, String>),
    /// What the student types changed.
    ExamInput(String),
    /// Send the student's answer.
    ExamSend,
    /// The examiner answered.
    ExamReplied(Result<String, String>),
    /// Record the verdicts as reviews.
    RecordExam,
    /// The verdicts were recorded.
    ExamRecorded(Result<u32, String>),
    /// Staged proposals and undo entries of AI clients.
    Mcp(crate::agent_mcp_types::McpMsg),
    /// Chat input text changed.
    ChatInput(String),
    /// Send chat message.
    ChatSend,
    /// Chat model answered.
    ChatReplied(Result<String, String>),
    /// Clear chat messages.
    ChatClear,
    /// Build the plain-language progress analysis (STORY-0254).
    ProgressRequest,
    /// The grounded progress prompt is ready, or why it could not be built.
    ProgressBuilt(Result<String, String>),
    /// The model's progress report, or why it failed.
    ProgressReplied(Result<String, String>),
}

/// What a model answer is for, so the worker knows how to read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatPurpose {
    /// Interactive chat conversation.
    Chat,
    /// A wiki proposal; carries the item ids and stack folders the model was shown.
    Wiki(Vec<String>, Vec<String>),
    /// An exam turn.
    Exam,
    /// A standard prompt run with an attached file.
    Prompt,
    /// The local model's check of a case-study justification.
    Case,
    /// The plain-language progress report.
    Progress,
}
