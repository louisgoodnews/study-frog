//! EPIC-095 slice 2: a prompt graph compiles to the prompt text it stands for, pure and in edge order.

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::{GraphError, NodeKind, NodeSource};
use studyfrog_service::prompt_compile::compile_prompt;
use studyfrog_service::prompts::{PROMPTS, prompt_of, prompt_with};
use studyfrog_service::prompts_meta::params_of;

#[path = "prompt_compile_common/mod.rs"]
mod common;
use common::*;

#[test]
fn a_single_library_node_gives_the_library_prompt_byte_for_byte() {
    for source in PROMPTS {
        let g = graph(
            vec![node(
                "t",
                NodeKind::Trigger,
                NodeSource::Library {
                    id: source.id.to_owned(),
                    picks: BTreeMap::new(),
                },
            )],
            vec![],
        );
        let compiled = compile_prompt(&g, None, no_pick).expect("compiles");
        assert_eq!(compiled, prompt_of(source).text, "{}", source.id);
    }
}

#[test]
fn a_library_pick_is_resolved_by_option_name() {
    let source = PROMPTS
        .iter()
        .find(|s| s.id == "explain")
        .expect("explain exists");
    let technical = params_of("explain")[0]
        .options
        .iter()
        .position(|(name, _)| *name == "Technical")
        .expect("Technical is an option");
    let mut picks = BTreeMap::new();
    picks.insert("depth".to_owned(), "Technical".to_owned());
    let g = graph(
        vec![node(
            "t",
            NodeKind::Trigger,
            NodeSource::Library {
                id: "explain".to_owned(),
                picks,
            },
        )],
        vec![],
    );
    let compiled = compile_prompt(&g, None, no_pick).expect("compiles");
    assert_eq!(compiled, prompt_with(source, &[("depth", technical)]).text);
}

#[test]
fn an_unknown_option_name_is_an_error_for_its_node() {
    let mut picks = BTreeMap::new();
    picks.insert("depth".to_owned(), "Nonsense".to_owned());
    let g = graph(
        vec![node(
            "t",
            NodeKind::Trigger,
            NodeSource::Library {
                id: "explain".to_owned(),
                picks,
            },
        )],
        vec![],
    );
    assert_eq!(
        compile_prompt(&g, None, no_pick),
        Err(GraphError::UnknownOption {
            node: "t".to_owned(),
            key: "depth".to_owned(),
            option: "Nonsense".to_owned(),
        })
    );
}

#[test]
fn blank_pieces_are_normalised_and_joined_in_edge_order() {
    let g = graph(
        vec![
            node("t", NodeKind::Trigger, blank("Read the file.\n\n\n")),
            node("a", NodeKind::Action, blank("Write three questions.")),
        ],
        vec![edge("t", 0, "a")],
    );
    assert_eq!(
        compile_prompt(&g, None, no_pick).as_deref(),
        Ok("Read the file.\n\nWrite three questions.\n")
    );
}

#[test]
fn an_empty_blank_node_adds_nothing() {
    let g = graph(
        vec![
            node("t", NodeKind::Trigger, blank("Hello")),
            node("a", NodeKind::Action, blank("   ")),
        ],
        vec![edge("t", 0, "a")],
    );
    assert_eq!(compile_prompt(&g, None, no_pick).as_deref(), Ok("Hello\n"));
}

#[test]
fn a_graph_that_fails_the_checks_does_not_compile() {
    let no_trigger = graph(vec![node("a", NodeKind::Action, blank("x"))], vec![]);
    assert_eq!(
        compile_prompt(&no_trigger, None, no_pick),
        Err(GraphError::NoTrigger)
    );
    let unknown = graph(
        vec![node(
            "t",
            NodeKind::Trigger,
            NodeSource::Library {
                id: "no-such-prompt".to_owned(),
                picks: BTreeMap::new(),
            },
        )],
        vec![],
    );
    assert_eq!(
        compile_prompt(&unknown, None, no_pick),
        Err(GraphError::UnknownLibraryPrompt(
            "no-such-prompt".to_owned()
        ))
    );
}
