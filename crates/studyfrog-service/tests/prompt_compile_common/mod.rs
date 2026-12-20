//! Helpers for the prompt graph compile tests: small nodes, edges and graphs.

use studyfrog_core::prompt_graph::{Edge, Node, NodeKind, NodeSource, PromptGraph};

/// A node with the given id, kind and source.
pub fn node(id: &str, kind: NodeKind, source: NodeSource) -> Node {
    Node {
        id: id.to_owned(),
        kind,
        source,
        position: None,
    }
}

/// A blank source with the given text.
pub fn blank(text: &str) -> NodeSource {
    NodeSource::Blank(text.to_owned())
}

/// An edge from output `from_port` of `from` to the first input of `to`.
pub fn edge(from: &str, from_port: usize, to: &str) -> Edge {
    Edge {
        from: from.to_owned(),
        from_port,
        to: to.to_owned(),
        to_port: 0,
    }
}

/// A graph named `test`.
pub fn graph(nodes: Vec<Node>, edges: Vec<Edge>) -> PromptGraph {
    PromptGraph {
        name: "test".to_owned(),
        nodes,
        edges,
    }
}

/// A choice function that picks nothing.
pub fn no_pick(_: &str) -> Option<usize> {
    None
}
