//! Where the nodes of a prompt graph sit on the Builder canvas, in world units (EPIC-095 slice 3). Pure: a node's column is
//! the longest path from a trigger to it, and its row is the order the nodes were added in.

use studyfrog_core::prompt_graph::PromptGraph;

/// Width of a node, in world units.
pub const NODE_W: f64 = 170.0;
/// Height of a node, in world units.
pub const NODE_H: f64 = 56.0;
/// Distance from one column of nodes to the next.
const COLUMN_GAP: f64 = 240.0;
/// Distance from one row of nodes to the next.
const ROW_GAP: f64 = 84.0;

/// The top-left corner of each node, in world units, in the order of `graph.nodes`: where the user placed it (DEC-0114),
/// else where the layout puts it. A placed node takes no row.
pub fn positions(graph: &PromptGraph) -> Vec<(f64, f64)> {
    let depth = depths(graph);
    let columns = depth.iter().copied().max().map_or(0, |d| d + 1);
    let mut rows = vec![0usize; columns];
    depth
        .iter()
        .zip(&graph.nodes)
        .map(|(&col, node)| match node.position {
            Some((x, y)) => (f64::from(x), f64::from(y)),
            None => {
                let row = rows[col];
                rows[col] += 1;
                (col as f64 * COLUMN_GAP, row as f64 * ROW_GAP)
            }
        })
        .collect()
}

/// The index of the node with this id, if the graph has one.
pub fn index_of(graph: &PromptGraph, id: &str) -> Option<usize> {
    graph.nodes.iter().position(|n| n.id == id)
}

/// The column of each node: zero for a node no edge enters, else one more than the deepest node that feeds it.
fn depths(graph: &PromptGraph) -> Vec<usize> {
    let mut depth = vec![0usize; graph.nodes.len()];
    // Each pass follows every edge once. A graph without a loop settles within one pass per node; a loop stops at
    // the pass count instead of running on.
    for _ in 0..graph.nodes.len() {
        for edge in &graph.edges {
            let (Some(from), Some(to)) = (index_of(graph, &edge.from), index_of(graph, &edge.to)) else {
                continue;
            };
            depth[to] = depth[to].max(depth[from] + 1);
        }
    }
    depth
}

/// The centre of the box that holds every node, in world units; the origin for an empty graph.
pub fn centre(points: &[(f64, f64)]) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    let (min_x, min_y, max_x, max_y) = points.iter().fold(
        (f64::MAX, f64::MAX, f64::MIN, f64::MIN),
        |(a, b, c, d), &(x, y)| (a.min(x), b.min(y), c.max(x + NODE_W), d.max(y + NODE_H)),
    );
    ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0)
}

/// The pan that puts the centre of the graph in the middle of the canvas, when the canvas first opens.
pub fn initial_pan(points: &[(f64, f64)]) -> (f64, f64) {
    let (x, y) = centre(points);
    (-x, -y)
}

/// Where port `index` of `count` sits along a node's side, as a fraction of its height. The ports are spread evenly.
pub fn port_fraction(index: usize, count: usize) -> f32 {
    (index + 1) as f32 / (count + 1) as f32
}

#[cfg(test)]
mod tests;
