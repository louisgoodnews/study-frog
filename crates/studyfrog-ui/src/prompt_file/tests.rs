//! Unit tests of the pure checks of the Builder's saved prompts (EPIC-095 slice 7).

use studyfrog_core::prompt_graph::PromptGraph;
use studyfrog_service::prompts::PROMPTS;

use super::checks::{has_unsaved, name_refusal};
use super::types::Refusal;

/// A graph with the given name and no nodes.
fn named(name: &str) -> PromptGraph {
    PromptGraph {
        name: name.to_owned(),
        ..PromptGraph::default()
    }
}

/// With no graph there is nothing unsaved, whatever the saved copy is.
#[test]
fn no_graph_has_nothing_unsaved() {
    assert!(!has_unsaved(None, None));
    assert!(!has_unsaved(None, Some(&named("a"))));
}

/// A graph that no saved file matches has unsaved changes.
#[test]
fn a_graph_without_a_saved_copy_is_unsaved() {
    assert!(has_unsaved(Some(&named("a")), None));
}

/// A graph equal to its saved copy has no unsaved changes.
#[test]
fn a_graph_equal_to_its_saved_copy_is_saved() {
    let g = named("a");
    assert!(!has_unsaved(Some(&g), Some(&g.clone())));
}

/// A graph that differs from its saved copy has unsaved changes.
#[test]
fn a_changed_graph_is_unsaved() {
    assert!(has_unsaved(Some(&named("b")), Some(&named("a"))));
}

/// An empty name, or one of spaces only, is refused.
#[test]
fn an_empty_name_is_refused() {
    assert_eq!(name_refusal(""), Some(Refusal::NameEmpty));
    assert_eq!(name_refusal("   "), Some(Refusal::NameEmpty));
}

/// A name with a path separator is refused: it cannot be a file name.
#[test]
fn a_name_that_is_not_a_file_name_is_refused() {
    assert_eq!(name_refusal("a/b"), Some(Refusal::NameNotFile("a/b".to_owned())));
}

/// A built-in prompt's name is refused whatever its case.
#[test]
fn a_built_in_name_is_refused_in_any_case() {
    let id = PROMPTS[0].id;
    assert_eq!(
        name_refusal(&id.to_uppercase()),
        Some(Refusal::NameBuiltin(id.to_uppercase()))
    );
}

/// An ordinary name is accepted, with its spaces at the ends taken away first.
#[test]
fn an_ordinary_name_is_accepted_and_trimmed_before_the_check() {
    assert_eq!(name_refusal("my-prompt"), None);
    assert_eq!(name_refusal("  my-prompt  "), None);
}
