//! Unit tests of the prompt graph model: structure checks, ports and cycles.

use crate::prompt_graph::validate::validate_structure;
use crate::prompt_graph::{Edge, GraphError, Node, NodeKind, NodeSource, PromptGraph};

/// A node with blank text, which the structure checks do not look at.
pub(super) fn node(id: &str, kind: NodeKind) -> Node {
    Node {
        id: id.to_owned(),
        kind,
        source: NodeSource::Blank(String::new()),
    }
}

/// An edge between two named ports.
pub(super) fn edge(from: &str, from_port: usize, to: &str, to_port: usize) -> Edge {
    Edge {
        from: from.to_owned(),
        from_port,
        to: to.to_owned(),
        to_port,
    }
}

/// A graph from nodes and edges, with the name `test`.
pub(super) fn graph(nodes: Vec<Node>, edges: Vec<Edge>) -> PromptGraph {
    PromptGraph {
        name: "test".to_owned(),
        nodes,
        edges,
    }
}

/// Trigger, then action, then task: a valid chain.
fn chain() -> PromptGraph {
    graph(
        vec![
            node("t", NodeKind::Trigger),
            node("a", NodeKind::Action),
            node("k", NodeKind::Task),
        ],
        vec![edge("t", 0, "a", 0), edge("a", 0, "k", 0)],
    )
}

#[test]
fn a_chain_of_compatible_ports_is_valid() {
    assert_eq!(validate_structure(&chain()), Ok(()));
}

#[test]
fn a_condition_routes_to_either_branch() {
    let g = graph(
        vec![
            node("t", NodeKind::Trigger),
            node("c", NodeKind::Condition),
            node("a", NodeKind::Action),
        ],
        vec![edge("t", 0, "c", 0), edge("c", 1, "a", 0)],
    );
    assert_eq!(validate_structure(&g), Ok(()));
}

#[test]
fn a_self_loop_is_a_cycle() {
    let g = graph(vec![node("k", NodeKind::Task)], vec![edge("k", 0, "k", 0)]);
    assert_eq!(validate_structure(&g), Err(GraphError::Cycle));
}

#[test]
fn two_nodes_pointing_at_each_other_are_a_cycle() {
    let g = graph(
        vec![node("a", NodeKind::Task), node("b", NodeKind::Task)],
        vec![edge("a", 0, "b", 0), edge("b", 0, "a", 0)],
    );
    assert_eq!(validate_structure(&g), Err(GraphError::Cycle));
}

#[test]
fn an_edge_between_different_port_types_is_refused() {
    let g = graph(
        vec![node("t", NodeKind::Trigger), node("k", NodeKind::Task)],
        vec![edge("t", 0, "k", 0)],
    );
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::IncompatiblePorts {
            from: "t".to_owned(),
            to: "k".to_owned(),
        })
    );
}

#[test]
fn a_port_index_the_kind_does_not_offer_is_refused() {
    let g = graph(
        vec![node("t", NodeKind::Trigger), node("a", NodeKind::Action)],
        vec![edge("t", 1, "a", 0)],
    );
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::UnknownPort {
            node: "t".to_owned(),
            port: 1,
        })
    );
}

#[test]
fn a_trigger_has_no_input_port() {
    let g = graph(
        vec![node("a", NodeKind::Action), node("t", NodeKind::Trigger)],
        vec![edge("a", 0, "t", 0)],
    );
    assert!(matches!(
        validate_structure(&g),
        Err(GraphError::UnknownPort { .. })
    ));
}

#[test]
fn an_input_fed_by_two_edges_is_refused() {
    let g = graph(
        vec![
            node("t1", NodeKind::Trigger),
            node("t2", NodeKind::Trigger),
            node("a", NodeKind::Action),
        ],
        vec![edge("t1", 0, "a", 0), edge("t2", 0, "a", 0)],
    );
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::InputTaken {
            node: "a".to_owned(),
            port: 0,
        })
    );
}

#[test]
fn an_edge_to_a_missing_node_is_refused() {
    let g = graph(vec![node("t", NodeKind::Trigger)], vec![edge("t", 0, "x", 0)]);
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::UnknownNode("x".to_owned()))
    );
}
