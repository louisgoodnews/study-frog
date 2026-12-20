//! Changes to a prompt graph made by the editor (EPIC-095 slices 4 and removal): adding a node, connecting two ports,
//! removing a node or an edge. Each change is checked before it is kept, so the graph never holds a refused edge.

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

/// Removes the node with this id and every edge that touches it. Returns false, and changes nothing, when no node has
/// the id. The graph may lose its last trigger; saving it as a draft is still allowed.
pub fn remove_node(graph: &mut PromptGraph, id: &str) -> bool {
    let before = graph.nodes.len();
    graph.nodes.retain(|n| n.id != id);
    if graph.nodes.len() == before {
        return false;
    }
    graph.edges.retain(|e| e.from != id && e.to != id);
    true
}

/// Removes the edge equal to `edge`. Returns false, and changes nothing, when the graph has no such edge.
pub fn remove_edge(graph: &mut PromptGraph, edge: &Edge) -> bool {
    match graph.edges.iter().position(|e| e == edge) {
        Some(at) => {
            graph.edges.remove(at);
            true
        }
        None => false,
    }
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
