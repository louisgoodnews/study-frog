//! Unit tests of the reducer's undo: each kind of change is undone, a refusal records nothing, and the history is bounded.

use studyfrog_core::prompt_graph::{Edge, NodeKind, NodeSource};

use super::super::undo::LIMIT;
use super::super::{EditMsg, Model, reduce};
use super::{link, model};

/// An add message for a blank node of this kind.
fn add(kind: NodeKind) -> EditMsg {
    EditMsg::Add {
        kind,
        source: NodeSource::Blank(String::new()),
    }
}

/// A graph t -> a with one trigger and one action.
fn pair() -> Model {
    reduce(
        model(&[("t", NodeKind::Trigger), ("a", NodeKind::Action)]),
        link("t", 0, "a", 0),
    )
}

#[test]
fn undo_restores_after_add() {
    let before = pair();
    let m = reduce(before.clone(), add(NodeKind::Task));
    assert_eq!(m.graph.nodes.len(), 3);
    let m = reduce(m, EditMsg::Undo);
    assert_eq!(m.graph, before.graph);
}

#[test]
fn undo_restores_after_move() {
    let before = pair();
    let m = reduce(
        before.clone(),
        EditMsg::Move {
            id: "a".into(),
            to: (10, 20),
        },
    );
    assert_eq!(m.graph.nodes[1].position, Some((10, 20)));
    let m = reduce(m, EditMsg::Undo);
    assert_eq!(m.graph.nodes[1].position, None);
    assert_eq!(m.graph, before.graph);
}

#[test]
fn undo_restores_after_connect() {
    let before = model(&[("t", NodeKind::Trigger), ("a", NodeKind::Action)]);
    let m = reduce(before.clone(), link("t", 0, "a", 0));
    assert_eq!(m.graph.edges.len(), 1);
    let m = reduce(m, EditMsg::Undo);
    assert!(m.graph.edges.is_empty());
    assert_eq!(m.graph, before.graph);
}

#[test]
fn undo_restores_after_remove_node() {
    let before = pair();
    let m = reduce(before.clone(), EditMsg::RemoveNode("a".into()));
    assert!(m.graph.edges.is_empty());
    let m = reduce(m, EditMsg::Undo);
    assert_eq!(m.graph, before.graph);
}

#[test]
fn undo_restores_after_remove_edge() {
    let before = pair();
    let edge = Edge {
        from: "t".into(),
        from_port: 0,
        to: "a".into(),
        to_port: 0,
    };
    let m = reduce(before.clone(), EditMsg::RemoveEdge(edge));
    assert!(m.graph.edges.is_empty());
    let m = reduce(m, EditMsg::Undo);
    assert_eq!(m.graph, before.graph);
}

#[test]
fn a_refused_connect_records_nothing_to_undo() {
    let m = reduce(model(&[("t", NodeKind::Trigger), ("k", NodeKind::Task)]), add(NodeKind::Action));
    let steps = m.view.history.steps.len();
    let m = reduce(m, link("t", 0, "k", 0));
    assert!(m.view.error.is_some());
    assert_eq!(m.view.history.steps.len(), steps);
}

#[test]
fn undo_with_nothing_to_undo_changes_nothing() {
    // `pair` records the connect it makes; this test needs an empty history.
    let mut before = pair();
    before.view.history = Default::default();
    let m = reduce(before.clone(), EditMsg::Undo);
    assert_eq!(m.graph, before.graph);
}

#[test]
fn the_undo_history_is_bounded() {
    let mut m = model(&[]);
    for _ in 0..LIMIT + 5 {
        m = reduce(m, add(NodeKind::Action));
    }
    assert_eq!(m.graph.nodes.len(), LIMIT + 5);
    assert_eq!(m.view.history.steps.len(), LIMIT);
    for _ in 0..LIMIT {
        m = reduce(m, EditMsg::Undo);
    }
    assert_eq!(m.graph.nodes.len(), 5);
    let m = reduce(m, EditMsg::Undo);
    assert_eq!(m.graph.nodes.len(), 5);
}
