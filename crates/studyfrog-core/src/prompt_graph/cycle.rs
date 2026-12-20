//! Cycle check for a prompt graph. A prompt runs once from its trigger, so a loop in the edges has no meaning.

use crate::prompt_graph::PromptGraph;

/// True when the edges form a cycle, including an edge from a node to itself. An edge that names an unknown node is
/// left out here; `validate` reports it.
pub fn has_cycle(graph: &PromptGraph) -> bool {
    let n = graph.nodes.len();
    let pairs = edge_pairs(graph);
    let mut indegree = vec![0usize; n];
    for &(_, to) in &pairs {
        indegree[to] += 1;
    }
    // Kahn's algorithm: repeatedly remove a node with no incoming edges. A cycle leaves nodes behind.
    let mut ready: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    let mut removed = 0;
    while let Some(node) = ready.pop() {
        removed += 1;
        release(&pairs, node, &mut indegree, &mut ready);
    }
    removed < n
}

/// Lowers the indegree of every node that `node` points to, and queues each one that reaches zero.
fn release(pairs: &[(usize, usize)], node: usize, indegree: &mut [usize], ready: &mut Vec<usize>) {
    for &(from, to) in pairs {
        if from == node {
            indegree[to] -= 1;
            if indegree[to] == 0 {
                ready.push(to);
            }
        }
    }
}

/// The edges as pairs of node indices. An edge that names an unknown node is left out.
fn edge_pairs(graph: &PromptGraph) -> Vec<(usize, usize)> {
    graph
        .edges
        .iter()
        .filter_map(|e| Some((index_of(graph, &e.from)?, index_of(graph, &e.to)?)))
        .collect()
}

/// The position of the node with this id, if there is one.
fn index_of(graph: &PromptGraph, id: &str) -> Option<usize> {
    graph.nodes.iter().position(|n| n.id == id)
}
