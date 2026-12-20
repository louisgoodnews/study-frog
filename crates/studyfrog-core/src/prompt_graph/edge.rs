//! An edge of a prompt graph: a link from an output port of one node to an input port of another.

/// A link from output port `from_port` of node `from` to input port `to_port` of node `to`. Nodes are named by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// The id of the node the edge leaves.
    pub from: String,
    /// The index of the output port on `from`, as listed by `ports_of`.
    pub from_port: usize,
    /// The id of the node the edge enters.
    pub to: String,
    /// The index of the input port on `to`, as listed by `ports_of`.
    pub to_port: usize,
}
