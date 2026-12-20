//! Unit tests of the reducer's connect: a valid edge, and each refusal kind leaves the graph as it was.

use studyfrog_core::prompt_graph::validate::GraphError;
use studyfrog_core::prompt_graph::{Edge, NodeKind};

use super::super::EditMsg;
use super::super::reduce;
use super::{link, model};
use crate::prompt_edit::EditMsg;

#[test]
fn a_valid_edge_is_added() {
    let m = reduce(
        model(&[("t", NodeKind::Trigger), ("a", NodeKind::Action)]),
        link("t", 0, "a", 0),
    );
    assert_eq!(m.graph.edges.len(), 1);
    assert_eq!(
        m.graph.edges[0],
        Edge {
            from: "t".into(),
            from_port: 0,
            to: "a".into(),
            to_port: 0
        }
    );
    assert_eq!(m.view.error, None);
}

#[test]
fn a_condition_branch_can_feed_an_action() {
    let m = reduce(
        model(&[
            ("t", NodeKind::Trigger),
            ("c", NodeKind::Condition),
            ("a", NodeKind::Action),
        ]),
        link("c", 1, "a", 0),
    );
    assert_eq!(m.view.error, None);
    assert_eq!(m.graph.edges.len(), 1);
}

#[test]
fn an_edge_between_ports_of_different_types_is_refused() {
    let before = model(&[("t", NodeKind::Trigger), ("k", NodeKind::Task)]);
    let m = reduce(before.clone(), link("t", 0, "k", 0));
    assert_eq!(
        m.view.error,
        Some(GraphError::IncompatiblePorts {
            from: "t".into(),
            to: "k".into(),
        })
    );
    assert_eq!(m.graph, before.graph);
}

#[test]
fn an_edge_from_a_port_the_kind_lacks_is_refused() {
    let m = reduce(
        model(&[("t", NodeKind::Trigger), ("a", NodeKind::Action)]),
        link("t", 1, "a", 0),
    );
    assert_eq!(
        m.view.error,
        Some(GraphError::UnknownPort {
            node: "t".into(),
            port: 1,
        })
    );
    assert!(m.graph.edges.is_empty());
}

#[test]
fn an_edge_to_a_node_that_does_not_exist_is_refused() {
    let m = reduce(model(&[("t", NodeKind::Trigger)]), link("t", 0, "nope", 0));
    assert_eq!(m.view.error, Some(GraphError::UnknownNode("nope".into())));
    assert!(m.graph.edges.is_empty());
}

#[test]
fn a_second_edge_into_an_input_is_refused() {
    let m = reduce(
        model(&[
            ("t1", NodeKind::Trigger),
            ("t2", NodeKind::Trigger),
            ("a", NodeKind::Action),
        ]),
        link("t1", 0, "a", 0),
    );
    let m = reduce(m, link("t2", 0, "a", 0));
    assert_eq!(
        m.view.error,
        Some(GraphError::InputTaken {
            node: "a".into(),
            port: 0,
        })
    );
    assert_eq!(m.graph.edges.len(), 1);
}

#[test]
fn an_edge_that_closes_a_loop_is_refused() {
    let before = model(&[("k", NodeKind::Task)]);
    let m = reduce(before.clone(), link("k", 0, "k", 0));
    assert_eq!(m.view.error, Some(GraphError::Cycle));
    assert_eq!(m.graph, before.graph);
}

#[test]
fn a_change_after_a_refusal_clears_the_error() {
    let m = reduce(model(&[("k", NodeKind::Task)]), link("k", 0, "k", 0));
    let m = reduce(
        m,
        EditMsg::Move {
            id: "k".into(),
            to: (0, 0),
        },
    );
    assert_eq!(m.view.error, None);
}
