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

/// Delete refuses without an open prompt, arms confirmation on the first click, then emits Delete and clears state.
#[test]
fn delete_arms_confirmation_then_emits_effect_and_clears_state() {
    use super::types::{FileEffect, FileMsg, FileNotice};
    use super::update;
    use crate::effect::Effect;
    use crate::state::State;

    let mut s = State::default();
    let fx = update(&mut s, FileMsg::Delete);
    assert!(fx.is_empty());
    assert_eq!(s.prompt_file.notice, Some(FileNotice::Refused(Refusal::NoOpenPrompt)));

    s.prompt_file.open = Some("my-prompt".to_owned());
    s.prompt_file.name = "my-prompt".to_owned();
    let fx = update(&mut s, FileMsg::Delete);
    assert!(fx.is_empty());
    assert!(s.prompt_file.confirm_delete);

    let fx = update(&mut s, FileMsg::Delete);
    assert_eq!(fx, vec![Effect::PromptFile(FileEffect::Delete("my-prompt".to_owned()))]);
    assert!(!s.prompt_file.confirm_delete);

    let fx = update(&mut s, FileMsg::Deleted(Ok("my-prompt".to_owned())));
    assert_eq!(fx, vec![Effect::PromptFile(FileEffect::List)]);
    assert_eq!(s.prompt_file.open, None);
    assert!(s.prompt_file.name.is_empty());
    assert_eq!(s.prompt_file.notice, Some(FileNotice::Deleted("my-prompt".to_owned())));
}

/// Export refuses without a loaded graph, emits Export when present, and records success or cancellation notices.
#[test]
fn export_refuses_without_graph_and_records_success_or_cancel() {
    use super::types::{FileEffect, FileMsg, FileNotice};
    use super::update;
    use crate::effect::Effect;
    use crate::state::State;

    let mut s = State::default();
    assert!(update(&mut s, FileMsg::Export).is_empty());
    assert_eq!(s.prompt_file.notice, Some(FileNotice::Refused(Refusal::NoGraph)));

    let g = named("draft");
    s.prompt_run.graph = Some(g.clone());
    assert_eq!(update(&mut s, FileMsg::Export), vec![Effect::PromptFile(FileEffect::Export(g))]);

    update(&mut s, FileMsg::Exported(Ok(Some("draft".to_owned()))));
    assert_eq!(s.prompt_file.notice, Some(FileNotice::Exported("draft".to_owned())));

    update(&mut s, FileMsg::Exported(Ok(None)));
    assert_eq!(s.prompt_file.notice, Some(FileNotice::ExportCancelled));
}
