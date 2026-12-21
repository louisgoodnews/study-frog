//! Unit tests of the reducer: adding and moving nodes, with the helpers the connect tests share. Connecting is in
//! `connect`. No window is needed.

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::{Node, NodeKind, NodeSource, PromptGraph, SourceRule};

use super::{EditMsg, Model, reduce};

mod connect;
mod remove;
mod undo;

/// The content a node of this kind gets in the tests: a rule for a condition, empty text otherwise.
fn content(kind: NodeKind) -> NodeSource {
    match kind {
        NodeKind::Condition => NodeSource::Rule(SourceRule::Code),
        _ => NodeSource::Blank(String::new()),
    }
}

/// A model whose graph has these nodes and no edges.
pub(super) fn model(nodes: &[(&str, NodeKind)]) -> Model {
    let nodes = nodes
        .iter()
        .map(|(id, kind)| Node {
            id: (*id).into(),
            kind: *kind,
            source: content(*kind),
            position: None,
        })
        .collect();
    Model {
        graph: PromptGraph {
            name: "test".into(),
            nodes,
            edges: Vec::new(),
        },
        view: Default::default(),
    }
}

/// A message that connects output `out` of node `from` to input `input` of node `to`.
pub(super) fn link(from: &str, out: usize, to: &str, input: usize) -> EditMsg {
    EditMsg::Connect {
        from: (from.into(), out),
        to: (to.into(), input),
    }
}

#[test]
fn add_gives_a_fresh_id_and_keeps_the_content() {
    let m = reduce(
        model(&[("trigger-1", NodeKind::Trigger)]),
        EditMsg::Add {
            kind: NodeKind::Action,
            source: NodeSource::Blank("Summarise".into()),
        },
    );
    assert_eq!(m.graph.nodes.len(), 2);
    assert_eq!(m.graph.nodes[1].id, "action-2");
    assert_eq!(m.graph.nodes[1].kind, NodeKind::Action);
    assert_eq!(
        m.graph.nodes[1].source,
        NodeSource::Blank("Summarise".into())
    );
    assert_eq!(m.view.error, None);
}

#[test]
fn add_skips_an_id_that_is_taken() {
    let m = reduce(
        model(&[("action-2", NodeKind::Action)]),
        EditMsg::Add {
            kind: NodeKind::Action,
            source: NodeSource::Blank(String::new()),
        },
    );
    assert_eq!(m.graph.nodes[1].id, "action-3");
}

#[test]
fn add_a_library_node_keeps_its_id() {
    let source = NodeSource::Library {
        id: "summary".into(),
        picks: BTreeMap::new(),
    };
    let m = reduce(
        model(&[]),
        EditMsg::Add {
            kind: NodeKind::Task,
            source: source.clone(),
        },
    );
    assert_eq!(m.graph.nodes[0].source, source);
}

#[test]
fn move_stores_the_position_in_the_graph() {
    let before = model(&[("a", NodeKind::Action), ("b", NodeKind::Task)]);
    let m = reduce(
        before.clone(),
        EditMsg::Move {
            id: "a".into(),
            to: (10, -4),
        },
    );
    assert_eq!(m.graph.nodes[0].position, Some((10, -4)));
    assert_eq!(m.graph.nodes[1].position, None);
    assert_eq!(m.graph.nodes[0].kind, NodeKind::Action);
    assert_eq!(m.graph.nodes[0].source, before.graph.nodes[0].source);
    assert_eq!(m.graph.edges, before.graph.edges);
    assert_eq!(m.view.error, before.view.error);
    assert_eq!(m.view.selection, before.view.selection);
    assert_eq!(m.view.notice, before.view.notice);
    // A move is a change: the graph before it is recorded for Undo (DEC-0115).
    assert_eq!(m.view.history.steps, vec![before.graph.clone()]);
}

#[test]
fn a_second_move_replaces_the_first_position() {
    let m = reduce(
        model(&[("a", NodeKind::Action)]),
        EditMsg::Move {
            id: "a".into(),
            to: (1, 1),
        },
    );
    let m = reduce(
        m,
        EditMsg::Move {
            id: "a".into(),
            to: (2, 3),
        },
    );
    assert_eq!(m.graph.nodes[0].position, Some((2, 3)));
}

#[test]
fn move_of_an_unknown_node_is_ignored() {
    let m = reduce(
        model(&[("a", NodeKind::Action)]),
        EditMsg::Move {
            id: "nope".into(),
            to: (1, 1),
        },
    );
    assert!(m.graph.nodes.iter().all(|n| n.position.is_none()));
}
