//! The edge checks of a prompt graph: both ends of an edge exist, their ports exist and have one type, and no
//! input port is fed twice. `validate` calls these before it checks cycles and reachability.

use crate::prompt_graph::validate::GraphError;
use crate::prompt_graph::{Edge, Node, PromptGraph, ports_of};

/// Every edge names existing nodes and ports of one type, and no input port is fed by two edges.
pub(super) fn check_edges(graph: &PromptGraph) -> Result<(), GraphError> {
    let mut fed: Vec<(&str, usize)> = Vec::new();
    for edge in &graph.edges {
        check_edge(graph, edge)?;
        if fed.contains(&(edge.to.as_str(), edge.to_port)) {
            return Err(GraphError::InputTaken {
                node: edge.to.clone(),
                port: edge.to_port,
            });
        }
        fed.push((edge.to.as_str(), edge.to_port));
    }
    Ok(())
}

/// One edge: both ends exist, both port indices are offered by their kinds, and the port types are equal. The editor
/// calls this before it adds an edge (EPIC-095 slice 4).
pub fn check_edge(graph: &PromptGraph, edge: &Edge) -> Result<(), GraphError> {
    let from = find(graph, &edge.from)?;
    let to = find(graph, &edge.to)?;
    let out_spec = ports_of(from.kind);
    let in_spec = ports_of(to.kind);
    let out = out_spec
        .outputs
        .get(edge.from_port)
        .ok_or_else(|| GraphError::UnknownPort {
            node: edge.from.clone(),
            port: edge.from_port,
        })?;
    let input = in_spec
        .inputs
        .get(edge.to_port)
        .ok_or_else(|| GraphError::UnknownPort {
            node: edge.to.clone(),
            port: edge.to_port,
        })?;
    if out != input {
        return Err(GraphError::IncompatiblePorts {
            from: edge.from.clone(),
            to: edge.to.clone(),
        });
    }
    Ok(())
}

/// The node with this id.
fn find<'a>(graph: &'a PromptGraph, id: &str) -> Result<&'a Node, GraphError> {
    graph
        .nodes
        .iter()
        .find(|n| n.id == id)
        .ok_or_else(|| GraphError::UnknownNode(id.to_owned()))
}
