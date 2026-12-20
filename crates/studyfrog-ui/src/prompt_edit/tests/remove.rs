//! Unit tests of the reducer's removal: a node with its edges and spot, an edge, the trigger notice, and selection.

use studyfrog_core::prompt_graph::{Edge, NodeKind};

use super::super::{EditMsg, Model, Notice, Selection, reduce};
use super::{link, model};

/// A graph t -> a -> k: a trigger, an action and a task, joined by two edges.
fn chain() -> Model {
    let m = reduce(
        model(&[
            ("t", NodeKind::Trigger),
            ("a", NodeKind::Action),
            ("k", NodeKind::Task),
        ]),
        link("t", 0, "a", 0),
    );
    reduce(m, link("a", 0, "k", 0))
}

#[test]
fn remove_node_also_removes_its_edges() {
    let m = reduce(chain(), EditMsg::RemoveNode("a".into()));
    let ids: Vec<&str> = m.graph.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["t", "k"]);
    assert!(m.graph.edges.is_empty());
    assert_eq!(m.view.error, None);
}

#[test]
fn remove_node_keeps_the_other_positions() {
    let m = reduce(
        chain(),
        EditMsg::Move {
            id: "k".into(),
            to: (3, 4),
        },
    );
    let m = reduce(m, EditMsg::RemoveNode("a".into()));
    let k = m.graph.nodes.iter().find(|n| n.id == "k").expect("k stays");
    assert_eq!(k.position, Some((3, 4)));
}

#[test]
fn remove_edge_removes_only_that_edge() {
    let edge = Edge {
        from: "t".into(),
        from_port: 0,
        to: "a".into(),
        to_port: 0,
    };
    let m = reduce(chain(), EditMsg::RemoveEdge(edge));
    assert_eq!(m.graph.nodes.len(), 3);
    assert_eq!(m.graph.edges.len(), 1);
    assert_eq!(m.graph.edges[0].from, "a");
}

#[test]
fn removing_the_last_trigger_leaves_a_notice_not_an_error() {
    let m = reduce(chain(), EditMsg::RemoveNode("t".into()));
    assert_eq!(m.view.notice, Some(Notice::NoTrigger));
    assert_eq!(m.view.error, None);
    assert_eq!(m.graph.nodes.len(), 2);
}

#[test]
fn removing_an_unknown_node_changes_nothing() {
    let before = chain();
    let m = reduce(before.clone(), EditMsg::RemoveNode("nope".into()));
    assert_eq!(m.graph, before.graph);
    // `chain` recorded its two connects; the refused removal must add nothing to them.
    assert_eq!(m.view.history.steps, before.view.history.steps);
}

#[test]
fn removing_the_selected_node_clears_the_selection() {
    let m = reduce(
        chain(),
        EditMsg::Select(Some(Selection::Node("a".into()))),
    );
    let m = reduce(m, EditMsg::RemoveNode("a".into()));
    assert_eq!(m.view.selection, None);
}

#[test]
fn select_is_not_a_change() {
    let before = chain();
    let m = reduce(
        before.clone(),
        EditMsg::Select(Some(Selection::Node("t".into()))),
    );
    assert_eq!(m.graph, before.graph);
    // `chain` recorded its two connects; selecting must add nothing to them.
    assert_eq!(m.view.history.steps, before.view.history.steps);
    assert_eq!(m.view.selection, Some(Selection::Node("t".into())));
}
