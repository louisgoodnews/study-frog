//! Refusals that name a reason: a missing start, two starts, a loop with no stop, an unknown node.

use studyfrog_rehearsal::learn_graph::{NodeKind, Refusal, check, reason};

use super::{graph, node, wire};

#[test]
fn a_graph_without_a_start_is_refused_with_the_reason() {
    let g = graph(
        vec![node("show", NodeKind::Present), node("end", NodeKind::Stop)],
        vec![wire("show", "end")],
    );
    let refusals = check(&g);
    assert!(refusals.contains(&Refusal::NoStart));
    assert!(reason(&Refusal::NoStart).contains("no start"));
}

#[test]
fn two_starts_are_refused() {
    let g = graph(
        vec![
            node("a", NodeKind::Start),
            node("b", NodeKind::Start),
            node("end", NodeKind::Stop),
        ],
        vec![wire("a", "end"), wire("b", "end")],
    );
    assert!(
        check(&g)
            .iter()
            .any(|r| matches!(r, Refusal::SeveralStarts(ids) if ids.len() == 2))
    );
}

#[test]
fn a_loop_without_a_stop_is_refused_with_its_nodes() {
    let g = graph(
        vec![
            node("start", NodeKind::Start),
            node("show", NodeKind::Present),
            node("ask", NodeKind::Recall),
        ],
        vec![
            wire("start", "show"),
            wire("show", "ask"),
            wire("ask", "show"),
        ],
    );
    let refusals = check(&g);
    let looped = refusals
        .iter()
        .find_map(|r| match r {
            Refusal::LoopWithoutStop(ids) => Some(ids.clone()),
            _ => None,
        })
        .expect("the loop is refused");
    assert_eq!(looped, vec!["ask".to_owned(), "show".to_owned()]);
    assert!(reason(&refusals[0]).len() > 10);
}

#[test]
fn a_wire_to_an_unknown_node_is_refused() {
    let g = graph(
        vec![node("start", NodeKind::Start), node("end", NodeKind::Stop)],
        vec![wire("start", "ghost"), wire("start", "end")],
    );
    assert!(check(&g).iter().any(|r| matches!(
        r,
        Refusal::UnknownNode { node, .. } if node == "ghost"
    )));
}
