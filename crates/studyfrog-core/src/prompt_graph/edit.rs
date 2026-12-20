//! Changes to a prompt graph made by the editor (EPIC-095 slice 4): adding a node and connecting two ports. Each change
//! is checked before it is kept, so the graph never holds a refused edge.

use crate::prompt_graph::cycle::has_cycle;
use crate::prompt_graph::validate::{GraphError, check_edge};
use crate::prompt_graph::{Edge, Node, NodeKind, NodeSource, PromptGraph};

/// Adds a node of this kind and content at the end of the graph, with an id no other node has. Returns the id.
pub fn add_node(graph: &mut PromptGraph, kind: NodeKind, source: NodeSource) -> String {
    let id = fresh_id(graph, kind);
    graph.nodes.push(Node {
        id: id.clone(),
        kind,
        source,
        position: None,
    });
    id
}

/// Adds an edge if it is valid: its ports must exist and have one type (`check_edge`), its input must be free, and it must
/// not close a loop. A refused edge leaves the graph as it was.
pub fn connect(graph: &mut PromptGraph, edge: Edge) -> Result<(), GraphError> {
    check_edge(graph, &edge)?;
    if graph
        .edges
        .iter()
        .any(|e| e.to == edge.to && e.to_port == edge.to_port)
    {
        return Err(GraphError::InputTaken {
            node: edge.to,
            port: edge.to_port,
        });
    }
    graph.edges.push(edge);
    if has_cycle(graph) {
        graph.edges.pop();
        return Err(GraphError::Cycle);
    }
    Ok(())
}

/// A new id for a node of this kind, such as `task-3`, that no node of the graph has yet.
fn fresh_id(graph: &PromptGraph, kind: NodeKind) -> String {
    let stem = match kind {
        NodeKind::Trigger => "trigger",
        NodeKind::Action => "action",
        NodeKind::Condition => "condition",
        NodeKind::Task => "task",
    };
    let mut n = graph.nodes.len() + 1;
    loop {
        let id = format!("{stem}-{n}");
        if !graph.nodes.iter().any(|node| node.id == id) {
            return id;
        }
        n += 1;
    }
}
