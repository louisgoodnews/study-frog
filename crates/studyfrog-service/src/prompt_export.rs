//! Exporting a prompt graph as a Markdown file (EPIC-095 slice 6). Explicit only: the caller asks, and the file goes
//! into the folder given. The file holds the compiled prompt text under the prompt's name as a heading. An existing
//! file is never overwritten.

use std::path::{Path, PathBuf};

use studyfrog_config::prompt_graph::file_name_for;
use studyfrog_core::prompt_graph::PromptGraph;

use crate::create::write_new;
use crate::prompt_compile::compile_prompt;
use crate::session::ServiceError;

/// Write `graph` as `<name>.md` in `dir`. `attached` is the file the user gives, and `choose` picks the branch of each
/// condition when there is none (see `compile_prompt`).
pub fn export_prompt(
    dir: &Path,
    graph: &PromptGraph,
    attached: Option<&str>,
    choose: impl Fn(&str) -> Option<usize>,
) -> Result<PathBuf, ServiceError> {
    let file = file_name_for(&graph.name, "md").ok_or_else(|| {
        ServiceError::Invalid(format!("`{}` cannot be used as a file name", graph.name))
    })?;
    let path = dir.join(file);
    if path.exists() {
        return Err(ServiceError::Conflict(format!(
            "{} already exists",
            path.display()
        )));
    }
    let text = compile_prompt(graph, attached, choose)
        .map_err(|e| ServiceError::Invalid(format!("{e:?}")))?;
    write_new(&path, &format!("# {}\n\n{text}", graph.name))?;
    Ok(path)
}
