#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Learn-mode graphs (STORY-0198): a graph that cannot run is refused with the reason, and the shapes the
//! first version allows (linear, branching, a loop that a branch can leave) pass.

use studyfrog_rehearsal::learn_graph::{Edge, LearnGraph, Node, NodeKind, check};

#[path = "learn_graph/checks.rs"]
mod checks;
#[path = "learn_graph/refusals.rs"]
mod refusals;

fn node(id: &str, kind: NodeKind) -> Node {
    Node {
        id: id.into(),
        kind,
        label: id.into(),
    }
}

fn wire(from: &str, to: &str) -> Edge {
    Edge {
        from: from.into(),
        to: to.into(),
        when: None,
    }
}

fn when(from: &str, to: &str, cond: &str) -> Edge {
    Edge {
        from: from.into(),
        to: to.into(),
        when: Some(cond.into()),
    }
}

fn graph(nodes: Vec<Node>, edges: Vec<Edge>) -> LearnGraph {
    LearnGraph {
        name: "test".into(),
        nodes,
        edges,
    }
}

#[test]
fn a_linear_graph_runs() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("show", NodeKind::Present),
            node("ask", NodeKind::Recall),
            node("rate", NodeKind::Rate),
            node("next", NodeKind::Schedule),
            node("end", NodeKind::Stop),
        ],
        vec![
            wire("start", "show"),
            wire("show", "ask"),
            wire("ask", "rate"),
            wire("rate", "next"),
            wire("next", "end"),
        ],
    );
    assert!(check(&g).is_empty(), "{:?}", check(&g));
}

#[test]
fn a_branch_with_two_ways_on_runs() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("rate", NodeKind::Rate),
            node("pick", NodeKind::Branch),
            node("again", NodeKind::Schedule),
            node("good", NodeKind::Schedule),
            node("end", NodeKind::Stop),
        ],
        vec![
            wire("start", "rate"),
            wire("rate", "pick"),
            when("pick", "again", "again"),
            when("pick", "good", "default"),
            wire("again", "end"),
            wire("good", "end"),
        ],
    );
    assert!(check(&g).is_empty(), "{:?}", check(&g));
}

#[test]
fn a_loop_that_a_branch_can_leave_runs() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("show", NodeKind::Present),
            node("rate", NodeKind::Rate),
            node("pick", NodeKind::Branch),
            node("next", NodeKind::Schedule),
            node("end", NodeKind::Stop),
        ],
        vec![
            wire("start", "show"),
            wire("show", "rate"),
            wire("rate", "pick"),
            when("pick", "show", "again"),
            when("pick", "next", "default"),
            wire("next", "end"),
        ],
    );
    assert!(check(&g).is_empty(), "{:?}", check(&g));
}
