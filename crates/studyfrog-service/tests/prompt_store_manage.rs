//! EPIC-095 slice 6: renaming, deleting and exporting saved prompt graphs, inside a temporary folder the test makes.
//! Not compiled or run in this session (DEC-0087).

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::fs;

use studyfrog_core::prompt_graph::{NodeKind, NodeSource, SourceRule};
use studyfrog_service::prompt_compile::compile_prompt;
use studyfrog_service::prompt_export::export_prompt;
use studyfrog_service::prompt_store::{
    delete_prompt, list_prompts, open_prompt, rename_prompt, save_prompt,
};
use studyfrog_service::session::ServiceError;

#[path = "prompt_store_common/mod.rs"]
mod common;
use common::*;

#[test]
fn rename_moves_the_prompt_and_changes_its_name() {
    let t = temp_dir("rename");
    save_prompt(&prompts_dir(&t), &saved("old")).expect("saves");
    rename_prompt(&prompts_dir(&t), "old", "new").expect("renames");
    assert_eq!(
        list_prompts(&prompts_dir(&t)).unwrap(),
        vec!["new".to_owned()]
    );
    assert_eq!(
        open_prompt(&prompts_dir(&t), "new").expect("opens").name,
        "new"
    );
}

#[test]
fn rename_refuses_a_taken_name_and_a_built_in_name() {
    let t = temp_dir("rename-refuse");
    save_prompt(&prompts_dir(&t), &saved("a")).expect("saves");
    save_prompt(&prompts_dir(&t), &saved("b")).expect("saves");
    assert!(matches!(
        rename_prompt(&prompts_dir(&t), "a", "b"),
        Err(ServiceError::Conflict(_))
    ));
    assert!(is_invalid(&rename_prompt(
        &prompts_dir(&t),
        "a",
        "flashcards"
    )));
    assert_eq!(list_prompts(&prompts_dir(&t)).unwrap(), vec!["a", "b"]);
}

#[test]
fn delete_removes_a_saved_prompt_and_refuses_built_in_or_missing_ones() {
    let t = temp_dir("delete");
    save_prompt(&prompts_dir(&t), &saved("gone")).expect("saves");
    delete_prompt(&prompts_dir(&t), "gone").expect("deletes");
    assert!(list_prompts(&prompts_dir(&t)).unwrap().is_empty());
    assert!(is_invalid(&delete_prompt(&prompts_dir(&t), "questions")));
    assert!(matches!(
        delete_prompt(&prompts_dir(&t), "gone"),
        Err(ServiceError::Io(_))
    ));
}

#[test]
fn export_writes_the_compiled_prompt_as_markdown_and_never_overwrites() {
    let t = temp_dir("export");
    let vault = t.0.join("vault");
    let g = saved("Questions notes");
    let path = export_prompt(&vault, &g, None, no_pick).expect("exports");
    assert_eq!(path, vault.join("Questions notes.md"));
    let compiled = compile_prompt(&g, None, no_pick).expect("compiles");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        format!("# Questions notes\n\n{compiled}")
    );
    assert!(matches!(
        export_prompt(&vault, &g, None, no_pick),
        Err(ServiceError::Conflict(_))
    ));
}

#[test]
fn export_of_a_condition_with_no_file_and_no_branch_picked_is_refused() {
    let t = temp_dir("export-branch");
    let mut g = saved("Branching");
    g.nodes[1] = node("c", NodeKind::Condition, NodeSource::Rule(SourceRule::Code));
    g.edges = vec![edge("t", 0, "c")];
    assert!(is_invalid(&export_prompt(
        &t.0.join("vault"),
        &g,
        None,
        no_pick
    )));
    assert!(!t.0.join("vault").join("Branching.md").exists());
}
