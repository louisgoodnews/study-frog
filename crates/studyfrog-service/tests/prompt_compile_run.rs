//! EPIC-095 slice 5: a graph runs as one compiled prompt text, sent with the attached file in the prompt run's form.

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use studyfrog_core::prompt_graph::{GraphError, NodeKind, NodeSource, PromptGraph, SourceRule};
use studyfrog_service::prompt_compile::{compile_prompt, graph_message};

#[path = "prompt_compile_common/mod.rs"]
mod common;
use common::*;

/// Trigger, then a condition on the file type, then one of two actions.
fn branching() -> PromptGraph {
    graph(
        vec![
            node("t", NodeKind::Trigger, blank("Start.")),
            node("c", NodeKind::Condition, NodeSource::Rule(SourceRule::Code)),
            node("a", NodeKind::Action, blank("Explain the code.")),
            node("b", NodeKind::Action, blank("Summarise the text.")),
        ],
        vec![edge("t", 0, "c"), edge("c", 0, "a"), edge("c", 1, "b")],
    )
}

#[test]
fn the_message_wraps_the_compiled_text_with_the_file_as_a_prompt_run_does() {
    let g = branching();
    let text = compile_prompt(&g, Some("main.rs"), no_pick).unwrap();
    assert_eq!(
        graph_message(&text, "main.rs", "fn main() {}"),
        "Start.\n\nExplain the code.\n\n\n---\nThe attached file is `main.rs`. Its text follows.\n\nfn main() {}\n"
    );
}

#[test]
fn with_no_file_the_picked_branch_is_compiled_and_the_branch_is_still_needed_before_the_pick() {
    let g = branching();
    assert_eq!(
        compile_prompt(&g, None, no_pick),
        Err(GraphError::BranchNeeded("c".to_owned()))
    );
    let picked = |id: &str| (id == "c").then_some(1usize);
    assert_eq!(
        compile_prompt(&g, None, picked).as_deref(),
        Ok("Start.\n\nSummarise the text.\n")
    );
}
