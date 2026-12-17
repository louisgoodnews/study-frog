use super::*;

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
