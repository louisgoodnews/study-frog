//! Unit tests of the condition rule, reachability from a trigger, and the file type a rule reads from a name.

use super::prompt_graph::{condition, edge, graph, node};
use crate::prompt_graph::validate::validate_structure;
use crate::prompt_graph::{
    GraphError, Node, NodeKind, NodeSource, PromptGraph, SourceRule, rule_of_file,
};

#[test]
fn a_condition_must_hold_a_rule() {
    let g = graph(
        vec![node("t", NodeKind::Trigger), node("c", NodeKind::Condition)],
        vec![edge("t", 0, "c", 0)],
    );
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::ConditionNeedsRule("c".to_owned()))
    );
}

#[test]
fn a_rule_on_a_kind_other_than_a_condition_is_refused() {
    let g = graph(
        vec![Node {
            id: "t".to_owned(),
            kind: NodeKind::Trigger,
            source: NodeSource::Rule(SourceRule::Pdf),
            position: None,
        }],
        vec![],
    );
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::RuleOnNonCondition("t".to_owned()))
    );
}

#[test]
fn a_graph_without_a_trigger_is_refused() {
    let g = graph(vec![node("a", NodeKind::Action)], vec![]);
    assert_eq!(validate_structure(&g), Err(GraphError::NoTrigger));
    assert_eq!(
        validate_structure(&PromptGraph::default()),
        Err(GraphError::NoTrigger)
    );
}

#[test]
fn a_node_no_trigger_reaches_is_refused() {
    let g = graph(
        vec![
            node("t", NodeKind::Trigger),
            node("a", NodeKind::Action),
            node("k", NodeKind::Task),
        ],
        vec![edge("t", 0, "a", 0)],
    );
    assert_eq!(
        validate_structure(&g),
        Err(GraphError::Unreachable("k".to_owned()))
    );
}

#[test]
fn both_branches_of_a_condition_are_reachable_through_it() {
    let g = graph(
        vec![
            node("t", NodeKind::Trigger),
            condition("c", SourceRule::Code),
            node("a", NodeKind::Action),
            node("b", NodeKind::Action),
        ],
        vec![
            edge("t", 0, "c", 0),
            edge("c", 0, "a", 0),
            edge("c", 1, "b", 0),
        ],
    );
    assert_eq!(validate_structure(&g), Ok(()));
}

#[test]
fn a_file_type_comes_from_its_extension() {
    assert_eq!(rule_of_file("notes.MD"), SourceRule::Markdown);
    assert_eq!(rule_of_file("lecture.pdf"), SourceRule::Pdf);
    assert_eq!(rule_of_file("cards.csv"), SourceRule::Csv);
    assert_eq!(rule_of_file("main.rs"), SourceRule::Code);
    assert_eq!(rule_of_file("photo.png"), SourceRule::Other);
    assert_eq!(rule_of_file("README"), SourceRule::Other);
}
