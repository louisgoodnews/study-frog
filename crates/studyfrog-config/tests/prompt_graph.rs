//! Tests of the prompt graph file: the round trip, and the errors a hand-edited file can produce.

use std::collections::BTreeMap;

use studyfrog_config::prompt_graph::{parse_prompt_graph, render_prompt_graph};
use studyfrog_core::prompt_graph::{Edge, Node, NodeKind, NodeSource, PromptGraph, SourceRule};

/// A graph with a library node, a blank node whose text has quotes and two lines, and one edge between them.
fn sample() -> PromptGraph {
    PromptGraph {
        name: "Questions from notes".to_owned(),
        nodes: vec![
            Node {
                id: "t".to_owned(),
                kind: NodeKind::Trigger,
                source: NodeSource::Library {
                    id: "questions".to_owned(),
                    picks: BTreeMap::new(),
                },
                position: None,
            },
            Node {
                id: "a".to_owned(),
                kind: NodeKind::Action,
                source: NodeSource::Blank(
                    "Write \"three\" questions.\nKeep them short.".to_owned(),
                ),
                position: None,
            },
        ],
        edges: vec![Edge {
            from: "t".to_owned(),
            from_port: 0,
            to: "a".to_owned(),
            to_port: 0,
        }],
    }
}

#[test]
fn a_graph_survives_a_render_and_parse() {
    let graph = sample();
    let text = render_prompt_graph(&graph).expect("renders");
    assert_eq!(parse_prompt_graph(&text), Ok(graph));
}

#[test]
fn the_rendered_file_has_the_header_comment() {
    let text = render_prompt_graph(&sample()).expect("renders");
    assert!(text.starts_with("# A StudyFrog prompt graph."));
}

#[test]
fn an_empty_graph_round_trips() {
    let graph = PromptGraph {
        name: "Empty".to_owned(),
        ..PromptGraph::default()
    };
    let text = render_prompt_graph(&graph).expect("renders");
    assert_eq!(parse_prompt_graph(&text), Ok(graph));
}

#[test]
fn an_unknown_key_is_an_error() {
    let text = "name = \"x\"\nowner = \"me\"\n";
    assert!(parse_prompt_graph(text).is_err());
}

#[test]
fn an_unknown_node_kind_is_an_error() {
    let text = "name = \"x\"\n\n[[node]]\nid = \"n\"\nkind = \"loop\"\ntext = \"hi\"\n";
    let err = parse_prompt_graph(text).expect_err("refused");
    assert!(err.message.contains("unknown node kind"));
}

#[test]
fn a_node_needs_exactly_one_source() {
    let both =
        "name = \"x\"\n\n[[node]]\nid = \"n\"\nkind = \"task\"\nlibrary = \"a\"\ntext = \"b\"\n";
    let neither = "name = \"x\"\n\n[[node]]\nid = \"n\"\nkind = \"task\"\n";
    assert!(parse_prompt_graph(both).is_err());
    assert!(parse_prompt_graph(neither).is_err());
}

#[test]
fn a_missing_name_is_an_error() {
    assert!(parse_prompt_graph("[[node]]\nid = \"n\"\n").is_err());
}

#[test]
fn a_library_node_keeps_its_picks_by_option_name() {
    let mut picks = BTreeMap::new();
    picks.insert("depth".to_owned(), "Core concepts".to_owned());
    let graph = PromptGraph {
        name: "Explain".to_owned(),
        nodes: vec![Node {
            id: "t".to_owned(),
            kind: NodeKind::Trigger,
            source: NodeSource::Library {
                id: "explain".to_owned(),
                picks,
            },
            position: None,
        }],
        edges: vec![],
    };
    let text = render_prompt_graph(&graph).expect("renders");
    assert!(text.contains("[node.picks]"), "{text}");
    assert_eq!(parse_prompt_graph(&text), Ok(graph));
}

#[test]
fn a_condition_keeps_its_rule_and_an_unknown_rule_is_an_error() {
    let graph = PromptGraph {
        name: "Branch".to_owned(),
        nodes: vec![Node {
            id: "c".to_owned(),
            kind: NodeKind::Condition,
            source: NodeSource::Rule(SourceRule::Csv),
            position: None,
        }],
        edges: vec![],
    };
    let text = render_prompt_graph(&graph).expect("renders");
    assert!(text.contains("rule = \"csv\""), "{text}");
    assert_eq!(parse_prompt_graph(&text), Ok(graph));
    let bad = "name = \"x\"\n\n[[node]]\nid = \"c\"\nkind = \"condition\"\nrule = \"poem\"\n";
    assert!(parse_prompt_graph(bad).is_err());
}

#[test]
fn picks_are_refused_on_a_blank_node() {
    let text = "name = \"x\"\n\n[[node]]\nid = \"a\"\nkind = \"action\"\ntext = \"hi\"\n\n[node.picks]\ndepth = \"Core\"\n";
    assert!(parse_prompt_graph(text).is_err());
}
