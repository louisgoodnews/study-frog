//! The state and messages of the assistant screen (ADR 0009).

pub mod ollama;
pub mod progress;
use studyfrog_agent::exam::ExamItem;
use studyfrog_agent::provider::{Message, Protocol};
use studyfrog_agent::wiki::{ContextItem, Proposal};
use studyfrog_service::agent::Connections;
use studyfrog_service::agent_vault::{Applied, WikiContext};

use crate::state::VaultInfo;

/// The parts of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentTab {
    /// Chat with the assistant.
    Chat,
    /// The models the user connected.
    #[default]
    Connections,
    /// Working the vault like a wiki.
    Wiki,
    /// Being examined.
    Exam,
    /// The plain-language progress analysis (STORY-0254).
    Progress,
    /// Ready-made prompts for an AI.
    Prompts,
}

pub use crate::agent_conn_types::{ConnForm, ExamState, FormEdit};

/// A request waiting for the user's go-ahead: what will be sent where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    /// The stacks included.
    pub stacks: Vec<(String, String)>,
    /// The items that would be sent.
    pub items: Vec<ContextItem>,
    /// Characters of item text.
    pub chars: usize,
    /// Items left out for lack of room.
    pub left_out: usize,
}

/// A proposal with the user's choice for each change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reviewing {
    /// What the model proposed.
    pub proposal: Proposal,
    /// Whether each change is accepted.
    pub accepted: Vec<bool>,
}

/// Everything about the assistant screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentState {
    /// The part on screen.
    pub tab: AgentTab,
    /// Connections and which have keys.
    pub connections: Connections,
    /// The connection in use.
    pub selected: Option<String>,
    /// The stacks the agent may read (folders).
    pub folders: Vec<String>,
    /// The new-connection form.
    pub form: ConnForm,
    /// What to do with the vault.
    pub instruction: String,
    /// Pages of a PDF to read as well: path, first and last page (0-based).
    pub pdf_pages: Option<(String, usize, usize)>,
    /// Read the user's own help pages as well.
    pub help_pages: bool,
    /// A wiki request waiting for the go-ahead.
    pub pending: Option<Pending>,
    /// A proposal being reviewed.
    pub reviewing: Option<Reviewing>,
    /// What applying a proposal did.
    pub applied: Option<Applied>,
    /// The exam.
    pub exam: ExamState,
    /// How many questions the exam asks.
    pub exam_count: String,
    /// A request is running.
    pub busy: bool,
    /// The last thing that went wrong.
    pub error: Option<String>,
    /// What AI clients staged or changed over MCP.
    pub mcp: crate::agent_mcp_types::McpUi,
    /// "Test connection": running tests and their outcomes.
    pub conn_tests: crate::agent_conn_test::ConnTests,
    /// The local-model setup: the audit, Ollama's status and the suggestions (STORY-0206).
    pub ollama: crate::agent_types::ollama::OllamaPanel,
    /// Chat messages.
    pub chat_messages: Vec<Message>,
    /// Chat input text.
    pub chat_input: String,
    /// Chat busy waiting for response.
    pub chat_busy: bool,
    /// The plain-language progress analysis.
    pub progress: progress::ProgressUi,
}

impl Default for AgentState {
    fn default() -> Self {
        AgentState {
            tab: AgentTab::default(),
            connections: Connections::default(),
            selected: None,
            folders: Vec::new(),
            form: ConnForm {
                name: String::new(),
                protocol: Protocol::Ollama,
                base_url: studyfrog_agent::provider::default_base_url(Protocol::Ollama).to_owned(),
                model: String::new(),
                key: String::new(),
            },
            instruction: "Organise these notes: add an Index note, link related notes, and make flashcards of the key facts.".to_owned(),
            pdf_pages: None,
            help_pages: false,
            pending: None,
            reviewing: None,
            applied: None,
            exam: ExamState::default(),
            exam_count: "5".to_owned(),
            busy: false,
            error: None,
            mcp: crate::agent_mcp_types::McpUi::default(),
            conn_tests: crate::agent_conn_test::ConnTests::default(),
            ollama: crate::agent_types::ollama::OllamaPanel::default(),
            chat_messages: Vec::new(),
            chat_input: String::new(),
            chat_busy: false,
            progress: progress::ProgressUi::default(),
        }
    }
}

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

pub use crate::agent_conn::{accepted_changes, selected_provider};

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
