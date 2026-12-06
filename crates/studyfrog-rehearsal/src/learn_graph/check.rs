//! Every reason a learn graph cannot run: duplicate or missing nodes, loops without a stop, unreachable nodes.

use std::collections::{BTreeMap, BTreeSet};

use crate::learn_refusal::Refusal;

use super::conditions::conditions;
use super::types::{LearnGraph, NodeKind};

/// Every reason the graph cannot run, in a stable order; empty when it can.
pub fn check(g: &LearnGraph) -> Vec<Refusal> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for n in &g.nodes {
        if !seen.insert(n.id.as_str()) {
            out.push(Refusal::DuplicateNode(n.id.clone()));
        }
    }
    let starts: Vec<String> = g
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Start)
        .map(|n| n.id.clone())
        .collect();
    match starts.len() {
        0 => out.push(Refusal::NoStart),
        1 => {}
        _ => out.push(Refusal::SeveralStarts(starts.clone())),
    }
    for e in &g.edges {
        for node in [&e.from, &e.to] {
            if !seen.contains(node.as_str()) {
                out.push(Refusal::UnknownNode {
                    from: e.from.clone(),
                    to: e.to.clone(),
                    node: node.clone(),
                });
            }
        }
    }
    out.extend(conditions(g));
    let adj = adjacency(g);
    for n in &g.nodes {
        let ways = adj.get(n.id.as_str()).map_or(0, Vec::len);
        match n.kind {
            NodeKind::Stop if ways > 0 => out.push(Refusal::StopHasExit(n.id.clone())),
            NodeKind::Stop => {}
            NodeKind::Branch if ways < 2 => out.push(Refusal::BranchNeedsTwoWays(n.id.clone())),
            NodeKind::Branch => {}
            _ if ways == 0 => out.push(Refusal::DeadEnd(n.id.clone())),
            _ => {}
        }
    }
    if let Some(start) = starts.first().filter(|_| starts.len() == 1) {
        let reached = reach(&adj, start);
        for n in &g.nodes {
            if !reached.contains(n.id.as_str()) {
                out.push(Refusal::Unreachable(n.id.clone()));
            }
        }
    }
    out.extend(loops_without_stop(g, &adj));
    out
}

/// The wires that leave each node, by the ids they enter. Wires to unknown nodes are left out.
fn adjacency(g: &LearnGraph) -> BTreeMap<&str, Vec<&str>> {
    let ids: BTreeSet<&str> = g.nodes.iter().map(|n| n.id.as_str()).collect();
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for e in &g.edges {
        if ids.contains(e.from.as_str()) && ids.contains(e.to.as_str()) {
            adj.entry(e.from.as_str()).or_default().push(e.to.as_str());
        }
    }
    adj
}

/// Every node reachable from `start`, the start included.
fn reach<'a>(adj: &BTreeMap<&'a str, Vec<&'a str>>, start: &'a str) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::from([start]);
    let mut stack = vec![start];
    while let Some(v) = stack.pop() {
        for &w in adj.get(v).map_or(&[][..], Vec::as_slice) {
            if seen.insert(w) {
                stack.push(w);
            }
        }
    }
    seen
}

/// One refusal per cycle group that has no stop: no stop node in it, and no branch in it that can leave it.
fn loops_without_stop(g: &LearnGraph, adj: &BTreeMap<&str, Vec<&str>>) -> Vec<Refusal> {
    let kinds: BTreeMap<&str, NodeKind> = g.nodes.iter().map(|n| (n.id.as_str(), n.kind)).collect();
    let mut groups: BTreeSet<BTreeSet<&str>> = BTreeSet::new();
    for n in &g.nodes {
        let id = n.id.as_str();
        let on_cycle = adj
            .get(id)
            .is_some_and(|succ| succ.iter().any(|s| reach(adj, s).contains(id)));
        if on_cycle {
            let group = reach(adj, id)
                .into_iter()
                .filter(|v| reach(adj, v).contains(id))
                .collect();
            groups.insert(group);
        }
    }
    let mut out = Vec::new();
    for group in groups {
        let stops = group.iter().any(|v| kinds.get(v) == Some(&NodeKind::Stop));
        let leaves = group.iter().any(|v| {
            kinds.get(v) == Some(&NodeKind::Branch)
                && adj
                    .get(v)
                    .is_some_and(|w| w.iter().any(|t| !group.contains(t)))
        });
        if !stops && !leaves {
            out.push(Refusal::LoopWithoutStop(
                group.iter().map(|s| s.to_string()).collect(),
            ));
        }
    }
    out
}
