//! The walk that collects the pieces of a graph in edge order, following only the branch each condition takes.

use studyfrog_core::prompt_graph::{
    GraphError, Node, NodeKind, NodeSource, PromptGraph, rule_of_file,
};

use super::piece::piece_of;

/// Adds the piece of `node` (when it has a non-empty one), then walks on through the edges leaving the port it takes.
/// Only a condition takes a port other than 0: the first branch when the file's type matches its rule, else the second.
pub(super) fn walk<C: Fn(&str) -> Option<usize>>(
    graph: &PromptGraph,
    node: &Node,
    file_name: Option<&str>,
    choose: &C,
    pieces: &mut Vec<String>,
) -> Result<(), GraphError> {
    let port = match node.kind {
        NodeKind::Condition => taken_port(node, file_name, choose)?,
        _ => 0,
    };
    if let Some(text) = piece_of(node)?.filter(|text| !text.is_empty()) {
        pieces.push(text);
    }
    for edge in graph
        .edges
        .iter()
        .filter(|e| e.from == node.id && e.from_port == port)
    {
        if let Some(next) = graph.nodes.iter().find(|n| n.id == edge.to) {
            walk(graph, next, file_name, choose, pieces)?;
        }
    }
    Ok(())
}

/// The port a condition takes: 0 when the attached file has its rule, 1 otherwise; with no file, what `choose` gives.
fn taken_port<C: Fn(&str) -> Option<usize>>(
    node: &Node,
    file_name: Option<&str>,
    choose: &C,
) -> Result<usize, GraphError> {
    match file_name {
        Some(name) => Ok(match &node.source {
            NodeSource::Rule(rule) if rule_of_file(name) == *rule => 0,
            _ => 1,
        }),
        None => choose(node.id.as_str()).ok_or_else(|| GraphError::BranchNeeded(node.id.clone())),
    }
}
