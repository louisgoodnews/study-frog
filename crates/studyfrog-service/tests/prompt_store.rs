//! EPIC-095 slice 6: saving, opening and listing saved prompt graphs, inside a temporary folder the test makes.
//! Not compiled or run in this session (DEC-0087).

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::fs;

use studyfrog_core::prompt_graph::NodeSource;
use studyfrog_service::prompt_normalise::normalise_blank;
use studyfrog_service::prompt_store::{list_prompts, open_prompt, save_prompt};

#[path = "prompt_store_common/mod.rs"]
mod common;
use common::*;

#[test]
fn save_then_open_gives_the_graph_back_with_its_blank_text_normalised() {
    let t = temp_dir("round");
    let g = saved("My questions");
    save_prompt(&prompts_dir(&t), &g).expect("saves");
    let back = open_prompt(&prompts_dir(&t), "My questions").expect("opens");
    assert_eq!(
        back.nodes[1].source,
        NodeSource::Blank(normalise_blank(OPEN_FENCE))
    );
    assert!(normalise_blank(OPEN_FENCE).ends_with("```\n"));
    assert_eq!(back.edges, g.edges);
    assert_eq!(
        fs::read_dir(prompts_dir(&t)).unwrap().count(),
        1,
        "no temporary file is left"
    );
}

#[test]
fn saving_the_same_name_replaces_the_saved_prompt() {
    let t = temp_dir("replace");
    save_prompt(&prompts_dir(&t), &saved("My notes")).expect("saves");
    let mut again = saved("My notes");
    again.nodes.truncate(1);
    again.edges.clear();
    save_prompt(&prompts_dir(&t), &again).expect("saves again");
    assert_eq!(
        open_prompt(&prompts_dir(&t), "My notes").expect("opens"),
        again
    );
    assert_eq!(
        list_prompts(&prompts_dir(&t)).unwrap(),
        vec!["My notes".to_owned()]
    );
}

#[test]
fn a_built_in_prompt_name_is_refused_on_save_and_nothing_is_written() {
    let t = temp_dir("builtin");
    assert!(is_invalid(&save_prompt(
        &prompts_dir(&t),
        &saved("questions")
    )));
    assert!(is_invalid(&save_prompt(
        &prompts_dir(&t),
        &saved("QUESTIONS")
    )));
    assert!(list_prompts(&prompts_dir(&t)).unwrap().is_empty());
}

#[test]
fn a_name_that_is_not_a_file_name_is_refused() {
    let t = temp_dir("names");
    for name in ["", "a/b", "x:y", ".hidden", "end.", " padded"] {
        assert!(
            is_invalid(&save_prompt(&prompts_dir(&t), &saved(name))),
            "{name:?}"
        );
    }
}

#[test]
fn list_is_sorted_and_empty_before_the_first_save() {
    let t = temp_dir("list");
    assert!(list_prompts(&prompts_dir(&t)).unwrap().is_empty());
    for name in ["beta", "alpha"] {
        save_prompt(&prompts_dir(&t), &saved(name)).expect("saves");
    }
    assert_eq!(
        list_prompts(&prompts_dir(&t)).unwrap(),
        vec!["alpha", "beta"]
    );
}
