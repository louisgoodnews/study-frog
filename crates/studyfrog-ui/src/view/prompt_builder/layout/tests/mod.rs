//! Unit tests of the layout: columns, rows, loops, ports, the centre, and stored positions. No window is needed.

use super::*;
use studyfrog_core::prompt_graph::{Edge, Node, NodeKind, NodeSource};

fn node(id: &str, kind: NodeKind) -> Node {
    Node {
        id: id.into(),
        kind,
        source: NodeSource::Blank(String::new()),
        position: None,
    }
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: from.into(),
        from_port: 0,
        to: to.into(),
        to_port: 0,
    }
}

fn graph(nodes: Vec<Node>, edges: Vec<Edge>) -> PromptGraph {
    PromptGraph {
        name: "t".into(),
        nodes,
        edges,
    }
}

#[test]
fn a_chain_runs_from_left_to_right() {
    let g = graph(
        vec![node("a", NodeKind::Trigger), node("b", NodeKind::Action), node("c", NodeKind::Task)],
        vec![edge("a", "b"), edge("b", "c")],
    );
    assert_eq!(
        positions(&g),
        vec![(0.0, 0.0), (COLUMN_GAP, 0.0), (2.0 * COLUMN_GAP, 0.0)]
    );
}

#[test]
fn unconnected_nodes_stack_in_rows() {
    let g = graph(vec![node("a", NodeKind::Trigger), node("b", NodeKind::Trigger)], Vec::new());
    assert_eq!(positions(&g), vec![(0.0, 0.0), (0.0, ROW_GAP)]);
}

#[test]
fn a_loop_still_gives_every_node_a_place() {
    let g = graph(
        vec![node("a", NodeKind::Action), node("b", NodeKind::Action)],
        vec![edge("a", "b"), edge("b", "a")],
    );
    assert_eq!(positions(&g).len(), 2);
}

#[test]
fn ports_are_spread_evenly() {
    assert!((port_fraction(0, 1) - 0.5).abs() < 1e-6);
    assert!((port_fraction(0, 2) - 1.0 / 3.0).abs() < 1e-6);
    assert!((port_fraction(1, 2) - 2.0 / 3.0).abs() < 1e-6);
}

#[test]
fn an_empty_graph_is_centred_on_the_origin() {
    assert_eq!(initial_pan(&[]), (0.0, 0.0));
}

#[test]
fn a_placed_node_keeps_its_position_and_takes_no_row() {
    let mut placed = node("a", NodeKind::Trigger);
    placed.position = Some((7, -9));
    let g = graph(vec![placed, node("b", NodeKind::Trigger)], Vec::new());
    assert_eq!(positions(&g), vec![(7.0, -9.0), (0.0, 0.0)]);
}
