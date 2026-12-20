//! Compiles a prompt graph to the prompt text it stands for (EPIC-095 slice 2). Pure: the caller gives the file the
//! user attached and, when there is none, the branch picked for each condition. Each library node gives its library
//! prompt and each blank node its normalised text, in edge order, and the branch not taken is left out.

mod piece;
mod picks;
mod walk;

use studyfrog_core::prompt_graph::validate::{check_library_refs, validate_structure};
use studyfrog_core::prompt_graph::{GraphError, NodeKind, PromptGraph};

use crate::prompts::{PROMPTS, Prompt, run_message};

/// The prompt text of a graph. `file_name` is the attached file; its type picks the branch of each condition. With no
/// file, `choose` gives the port (0 or 1) taken by the condition with the id it is passed, or `None` when unpicked,
/// which is `GraphError::BranchNeeded`. The graph is checked first, including that each library id is a library prompt.
pub fn compile_prompt(
    graph: &PromptGraph,
    file_name: Option<&str>,
    choose: impl Fn(&str) -> Option<usize>,
) -> Result<String, GraphError> {
    validate_structure(graph)?;
    check_library_refs(graph, |id| PROMPTS.iter().any(|p| p.id == id))?;
    let mut pieces = Vec::new();
    for node in graph.nodes.iter().filter(|n| n.kind == NodeKind::Trigger) {
        walk::walk(graph, node, file_name, &choose, &mut pieces)?;
    }
    Ok(join(&pieces))
}

/// The message that sends a compiled graph with the attached file, in the same form as a library prompt's message
/// (`prompts::run_message`), so a graph run goes through the existing prompt run.
pub fn graph_message(text: &str, file_name: &str, file_text: &str) -> String {
    let prompt = Prompt {
        id: "graph",
        title: String::new(),
        summary: String::new(),
        text: text.to_owned(),
    };
    run_message(&prompt, file_name, file_text)
}

/// The pieces, one after another with a blank line between. A piece that already ends in a newline gets one more
/// newline, not two, so a single piece is returned unchanged.
fn join(pieces: &[String]) -> String {
    let mut out = String::new();
    for piece in pieces {
        if !out.is_empty() {
            out.push_str(if out.ends_with('\n') { "\n" } else { "\n\n" });
        }
        out.push_str(piece);
    }
    out
}
