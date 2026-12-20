//! EPIC-095 slice 2: a condition takes the branch its file type gives, or the one the user picked.

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use studyfrog_core::prompt_graph::{GraphError, NodeKind, NodeSource, PromptGraph, SourceRule};
use studyfrog_service::prompt_compile::compile_prompt;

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
fn a_condition_takes_the_branch_its_file_type_gives() {
    let g = branching();
    assert_eq!(
        compile_prompt(&g, Some("main.rs"), no_pick).as_deref(),
        Ok("Start.\n\nExplain the code.\n")
    );
    assert_eq!(
        compile_prompt(&g, Some("notes.md"), no_pick).as_deref(),
        Ok("Start.\n\nSummarise the text.\n")
    );
}

#[test]
fn with_no_file_the_branch_the_user_picked_is_taken() {
    let g = branching();
    let picked = |id: &str| (id == "c").then_some(1usize);
    assert_eq!(
        compile_prompt(&g, None, picked).as_deref(),
        Ok("Start.\n\nSummarise the text.\n")
    );
}

#[test]
fn with_no_file_and_no_pick_the_branch_is_needed() {
    assert_eq!(
        compile_prompt(&branching(), None, no_pick),
        Err(GraphError::BranchNeeded("c".to_owned()))
    );
}

