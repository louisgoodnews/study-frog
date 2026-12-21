//! The prompt graph of EPIC-095: nodes that name a prompt-library entry or hold the user's own text, typed ports and
//! the edges between them. Pure data; the checks are in `prompt_graph::validate` and `prompt_graph::cycle`.

pub mod cycle;
pub mod edge;
pub mod edit;
pub mod fault_key;
pub mod node;
pub mod reach;
pub mod rule;
pub mod validate;
pub mod validate_edges;

pub use edge::Edge;
pub use node::{Node, NodeKind, NodeSource, PortSpec, PortType, ports_of};
pub use rule::{SourceRule, rule_of_file};
pub use validate::GraphError;
pub use validate_edges::check_edge;

/// A prompt as a graph: its name, its nodes in the order they were added, and the edges between their ports.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PromptGraph {
    /// The name the prompt is saved under.
    pub name: String,
    /// The nodes. Each node is referred to by its id, which is unique in the graph.
    pub nodes: Vec<Node>,
    /// The edges. Each one leads from an output port of a node to an input port of another.
    pub edges: Vec<Edge>,
}
