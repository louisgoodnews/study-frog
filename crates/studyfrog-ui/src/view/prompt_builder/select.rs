//! What a click on the Builder canvas selects (EPIC-095 removal and undo): the node under the pointer, else the edge whose
//! line passes near it. Pure: positions are in world units, as in `hit`.

use studyfrog_core::prompt_graph::{Edge, PromptGraph, ports_of};

use super::hit::{Hit, hit, port_at};
use super::layout::index_of;
use crate::prompt_edit::Selection;

/// How near, in world units, a pointer must be to an edge's line to select the edge.
pub const EDGE_REACH: f64 = 6.0;

/// The selection a click at `at` makes: the node whose title is hit, else the edge near `at`, else nothing. A click on a
/// port selects nothing.
pub fn select_at(graph: &PromptGraph, points: &[(f64, f64)], at: (f64, f64)) -> Option<Selection> {
    match hit(graph, points, at) {
        Some(Hit::Title(i)) => Some(Selection::Node(graph.nodes[i].id.clone())),
        Some(Hit::Port { .. }) => None,
        None => edge_at(graph, points, at).map(Selection::Edge),
    }
}

/// The edge whose line passes within `EDGE_REACH` of `at`. The later edge wins when two are near.
pub fn edge_at(graph: &PromptGraph, points: &[(f64, f64)], at: (f64, f64)) -> Option<Edge> {
    graph
        .edges
        .iter()
        .rev()
        .find(|edge| {
            ends(graph, points, edge)
                .is_some_and(|(a, b)| distance(at, a, b) <= EDGE_REACH)
        })
        .cloned()
}

/// Two world points: where an edge leaves and where it enters.
pub type Span = ((f64, f64), (f64, f64));

/// The world positions of the output port an edge leaves and the input port it enters. None when a node is unknown.
pub fn ends(
    graph: &PromptGraph,
    points: &[(f64, f64)],
    edge: &Edge,
) -> Option<Span> {
    let a = index_of(graph, &edge.from)?;
    let b = index_of(graph, &edge.to)?;
    let outputs = ports_of(graph.nodes[a].kind).outputs.len();
    let inputs = ports_of(graph.nodes[b].kind).inputs.len();
    Some((
        port_at(points[a], true, edge.from_port, outputs),
        port_at(points[b], false, edge.to_port, inputs),
    ))
}

/// The distance from `p` to the segment from `a` to `b`, in world units.
fn distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    };
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}
