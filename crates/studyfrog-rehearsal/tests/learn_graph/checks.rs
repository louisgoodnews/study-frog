//! Structural checks: dead ends, unreachable nodes, stops with exits, duplicate ids and bad conditions.

use studyfrog_rehearsal::learn_graph::{NodeKind, Refusal, check};

use super::{graph, node, when, wire};

#[test]
fn a_node_with_no_way_on_is_a_dead_end_and_an_island_is_unreachable() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("stuck", NodeKind::Present),
            node("end", NodeKind::Stop),
            node("island", NodeKind::Present),
            node("island-end", NodeKind::Stop),
        ],
        vec![
            wire("start", "stuck"),
            wire("start", "end"),
            wire("island", "island-end"),
        ],
    );
    let refusals = check(&g);
    assert!(refusals.contains(&Refusal::DeadEnd("stuck".into())));
    assert!(refusals.contains(&Refusal::Unreachable("island".into())));
}

#[test]
fn a_stop_with_a_way_on_and_a_branch_with_one_way_are_refused() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("pick", NodeKind::Branch),
            node("end", NodeKind::Stop),
            node("after", NodeKind::Log),
        ],
        vec![
            wire("start", "pick"),
            when("pick", "end", "any"),
            wire("end", "after"),
        ],
    );
    let refusals = check(&g);
    assert!(refusals.contains(&Refusal::BranchNeedsTwoWays("pick".into())));
    assert!(refusals.contains(&Refusal::StopHasExit("end".into())));
}

#[test]
fn two_nodes_with_one_id_are_refused() {
    let g = graph(
        vec![node("a", NodeKind::Start), node("a", NodeKind::Stop)],
        vec![],
    );
    assert!(check(&g).contains(&Refusal::DuplicateNode("a".into())));
}

#[test]
fn an_unknown_condition_and_a_branch_without_default_are_refused() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("pick", NodeKind::Branch),
            node("a", NodeKind::Stop),
            node("b", NodeKind::Stop),
        ],
        vec![
            wire("start", "pick"),
            when("pick", "a", "maybe"),
            when("pick", "b", "again"),
        ],
    );
    let refusals = check(&g);
    assert!(refusals.contains(&Refusal::UnknownCondition {
        from: "pick".into(),
        when: "maybe".into()
    }));
    assert!(refusals.contains(&Refusal::BranchNeedsDefault("pick".into())));
}
