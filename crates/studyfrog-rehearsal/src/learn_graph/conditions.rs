//! The condition rules of a graph: known branch words, and a default way on from every branch.

use crate::learn_refusal::Refusal;

use super::types::{CONDITIONS, LearnGraph, NodeKind};

/// The condition rules: every wire's condition is a known word, and every branch has a default way on.
pub(super) fn conditions(g: &LearnGraph) -> Vec<Refusal> {
    let mut out = Vec::new();
    for e in &g.edges {
        if let Some(w) = e.when.as_deref().filter(|w| !CONDITIONS.contains(w)) {
            out.push(Refusal::UnknownCondition {
                from: e.from.clone(),
                when: w.to_owned(),
            });
        }
    }
    for n in g.nodes.iter().filter(|n| n.kind == NodeKind::Branch) {
        let has_default = g
            .edges
            .iter()
            .any(|e| e.from == n.id && e.when.as_deref() == Some("default"));
        if !has_default {
            out.push(Refusal::BranchNeedsDefault(n.id.clone()));
        }
    }
    out
}
