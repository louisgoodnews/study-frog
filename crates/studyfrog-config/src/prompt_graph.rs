//! `prompt graph` files: a saved prompt built from nodes and edges, as TOML. Pure; the caller reads and writes the file.
//! The format follows ADR 0007: a prompt graph is not Markdown content, and TOML keeps its comments and is easy to edit.

mod file_name;
mod names;
mod raw;
mod raw_node;

pub use file_name::{NAME_MAX, file_name_for, valid_name};

use studyfrog_core::prompt_graph::PromptGraph;

use self::raw::{RawGraph, from_raw, to_raw};
use crate::error::{ConfigError, config_error, from_toml};

/// The comment written above a saved prompt graph, explaining the two kinds of node and the edge table.
const HEADER: &str = "# A StudyFrog prompt graph. Each [[node]] names a library prompt (`library`, with `picks` for the\n\
# choices changed), holds its own text (`text`), or is a condition's file type (`rule`). Each [[edge]] joins an\n\
# output port of one node to an input port of another.\n";

/// Parse a prompt graph file. Unknown keys, unknown node kinds and nodes without exactly one source are errors.
pub fn parse_prompt_graph(text: &str) -> Result<PromptGraph, ConfigError> {
    let raw: RawGraph = toml::from_str(text).map_err(|e| from_toml(text, &e))?;
    from_raw(raw)
}

/// Render a prompt graph as a TOML file with a header comment. Parsing the result gives the same graph back.
pub fn render_prompt_graph(graph: &PromptGraph) -> Result<String, ConfigError> {
    let body = toml::to_string(&to_raw(graph)).map_err(|e| config_error(None, e.to_string()))?;
    Ok(format!("{HEADER}{body}"))
}
