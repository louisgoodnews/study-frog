use super::*;
use crate::view::help::tr;

/// Every kind of node, in the order the form offers them.
pub const KINDS: [NodeKind; 8] = [
    NodeKind::Start,
    NodeKind::Present,
    NodeKind::Recall,
    NodeKind::Rate,
    NodeKind::Schedule,
    NodeKind::Log,
    NodeKind::Branch,
    NodeKind::Stop,
];

/// The conditions a branch wire may carry, in the order the form offers them.
pub const WHENS: [&str; 5] = ["again", "hard", "good", "easy", "default"];

/// The editor's fields: the stored modes, the open graph and its refusals, and the next node or wire.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnEditor {
    /// The stored modes (file names).
    pub modes: Vec<String>,
    /// The file the open graph was read from or saved to (`None` for a new mode).
    pub file: Option<String>,
    /// The graph being edited.
    pub graph: LearnGraph,
    /// The kind of the next node.
    pub kind: NodeKind,
    /// The label of the next node.
    pub label: String,
    /// The start of the next wire (a node id).
    pub from: String,
    /// The end of the next wire (a node id).
    pub to: String,
    /// The condition of the next wire (empty for a plain wire).
    pub when: String,
    /// Why the graph cannot be saved or run, in the order the check gives them (empty when it can).
    pub reasons: Vec<String>,
    /// The last thing that happened, for the form to say.
    pub notice: Option<String>,
    /// The custom report of the open mode, once asked for (opt-in; `None` until then).
    pub report: Option<studyfrog_store::learn_report::ModeReport>,
    /// Where each node is drawn on the canvas (a node without one is placed by its index).
    pub layout: Layout,
    /// The node the canvas last selected.
    pub selected: Option<String>,
    /// The wire the canvas last selected, by its index in the graph's wires.
    pub selected_wire: Option<usize>,
    /// Whether a click on a node starts or ends a wire (canvas connect mode).
    pub connecting: bool,
}

/// An empty new mode.
pub fn new_editor() -> LearnEditor {
    LearnEditor {
        modes: Vec::new(),
        file: None,
        graph: LearnGraph::default(),
        kind: NodeKind::Present,
        label: String::new(),
        from: String::new(),
        to: String::new(),
        when: String::new(),
        reasons: vec![
            tr("ui-editor-learn-need-name"),
            tr("ui-editor-learn-need-start"),
        ],
        notice: None,
        report: None,
        layout: Layout::new(),
        selected: None,
        selected_wire: None,
        connecting: false,
    }
}

/// What the editor asks the executor to do.
#[derive(Debug, Clone, PartialEq)]
pub enum LearnEffect {
    /// Read the names of the stored modes.
    List,
    /// Read one stored mode.
    Load(String),
    /// Save this mode with its canvas layout (only when it has no reasons to refuse).
    Save(Box<LearnGraph>, Layout),
    /// Start a practice-only run of the saved mode with this file name.
    Start(String),
    /// Read the custom report of the mode with this id (its file name without `.toml`).
    Report(String),
}
