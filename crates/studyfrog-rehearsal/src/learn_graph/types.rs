//! The nodes, wires and graph of a custom learn mode, and the conditions a branch wire may carry.

/// What a node does in a run: one pure step the engine can test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// Where a run begins. Exactly one per graph.
    Start,
    /// Show the item's prompt.
    Present,
    /// Ask for the answer (flip, or typed).
    Recall,
    /// Take a rating from the learner.
    Rate,
    /// Schedule the next review from the rating.
    Schedule,
    /// Record a line in the run's log, kept apart from the built-in modes.
    Log,
    /// Choose the next step by a condition on the wire (`when`). At least two ways on.
    Branch,
    /// Where a run ends. No way on.
    Stop,
}

/// A node of a learn mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Unique within the graph.
    pub id: String,
    /// What it does.
    pub kind: NodeKind,
    /// The text shown on the canvas.
    pub label: String,
}

/// A wire from one node to another. `when` is the condition of a branch's wire (empty elsewhere).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// The node the wire leaves.
    pub from: String,
    /// The node the wire enters.
    pub to: String,
    /// The branch condition, such as `again` or `good`.
    pub when: Option<String>,
}

/// A custom learn mode.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LearnGraph {
    /// The name the mode is known by (and its file's name).
    pub name: String,
    /// The nodes.
    pub nodes: Vec<Node>,
    /// The wires.
    pub edges: Vec<Edge>,
}

/// The conditions a branch wire may carry: the four ratings, and `default` for any other.
pub const CONDITIONS: [&str; 5] = ["again", "hard", "good", "easy", "default"];
