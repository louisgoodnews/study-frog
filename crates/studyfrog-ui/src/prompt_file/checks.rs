//! The pure checks of the Builder's saved prompts (EPIC-095 slice 7): whether the graph has changes no saved file has,
//! and why a name cannot be used. No file access; the service checks the same rules again before it writes.

use studyfrog_config::prompt_graph::file_name_for;
use studyfrog_core::prompt_graph::PromptGraph;
use studyfrog_service::prompts::PROMPTS;

use super::types::Refusal;

/// Whether the graph has changes that the saved copy does not have. No graph has none; a graph with no saved copy has some.
pub fn has_unsaved(graph: Option<&PromptGraph>, clean: Option<&PromptGraph>) -> bool {
    graph.is_some_and(|g| clean != Some(g))
}

/// Why `name` (trimmed) cannot be a saved prompt's name, if it cannot: empty, a built-in prompt's, or not a file name.
pub fn name_refusal(name: &str) -> Option<Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Some(Refusal::NameEmpty);
    }
    if PROMPTS.iter().any(|p| p.id.eq_ignore_ascii_case(name)) {
        return Some(Refusal::NameBuiltin(name.to_owned()));
    }
    if file_name_for(name, "toml").is_none() {
        return Some(Refusal::NameNotFile(name.to_owned()));
    }
    None
}
