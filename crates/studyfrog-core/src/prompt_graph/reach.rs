//! Reachability of a prompt graph: every node must be reached from a trigger through the edges, and a graph needs at
//! least one trigger. A node that no trigger reaches would be silently left out of the prompt, so it is an error.

use crate::prompt_graph::validate::GraphError;
use crate::prompt_graph::{NodeKind, PromptGraph};

/// Checks that the graph has a trigger and that every node is reachable from one. Edges are assumed to name existing
/// nodes; `validate_structure` checks that before it calls this.
pub fn check_reachable(graph: &PromptGraph) -> Result<(), GraphError> {
    let mut seen = vec![false; graph.nodes.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, node) in graph.nodes.iter().enumerate() {
        if node.kind == NodeKind::Trigger {
            seen[i] = true;
            stack.push(i);
        }
    }
    if stack.is_empty() {
        return Err(GraphError::NoTrigger);
    }
    while let Some(i) = stack.pop() {
        for edge in graph.edges.iter().filter(|e| e.from == graph.nodes[i].id) {
            if let Some(j) = graph
                .nodes
                .iter()
                .position(|n| n.id == edge.to)
                .filter(|&j| !seen[j])
            {
                seen[j] = true;
                stack.push(j);
            }
        }
    }
    match seen.iter().position(|reached| !reached) {
        Some(i) => Err(GraphError::Unreachable(graph.nodes[i].id.clone())),
        None => Ok(()),
    }
}
