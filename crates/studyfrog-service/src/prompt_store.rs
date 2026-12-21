//! Saved prompt graphs (EPIC-095 slice 6): each is a TOML file, `<name>.toml`, in the application's `prompts/` folder.
//! Saving normalises the text of blank nodes (R2). The built-in library prompts are never written or deleted.

mod checks;
mod manage;

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_config::error::describe_config_error;
use studyfrog_config::prompt_graph::{parse_prompt_graph, render_prompt_graph};
use studyfrog_core::prompt_graph::{NodeSource, PromptGraph};

use crate::create::write_new;
use crate::prompt_normalise::normalise_blank;
use crate::session::ServiceError;

pub use manage::{delete_prompt, rename_prompt};

use checks::{io_error, target};

/// Save a graph under its name in `dir`, replacing a saved prompt of that name. Blank text is normalised first.
/// Refused for a name that is not a file name or that is a built-in prompt.
pub fn save_prompt(dir: &Path, graph: &PromptGraph) -> Result<PathBuf, ServiceError> {
    let path = target(dir, &graph.name)?;
    let mut graph = graph.clone();
    for node in &mut graph.nodes {
        if let NodeSource::Blank(text) = &mut node.source {
            *text = normalise_blank(text);
        }
    }
    let text = render_prompt_graph(&graph)
        .map_err(|e| ServiceError::Invalid(describe_config_error(&e)))?;
    write_new(&path, &text)?;
    Ok(path)
}

/// Read the saved prompt `name` from `dir`.
pub fn open_prompt(dir: &Path, name: &str) -> Result<PromptGraph, ServiceError> {
    let path = target(dir, name)?;
    let text = fs::read_to_string(&path).map_err(|e| io_error(&path, e))?;
    parse_prompt_graph(&text).map_err(|e| ServiceError::Invalid(describe_config_error(&e)))
}

/// The names of the saved prompts in `dir`, sorted. A folder that does not exist yet has none.
pub fn list_prompts(dir: &Path) -> Result<Vec<String>, ServiceError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(dir, e)),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| io_error(dir, e))?;
        let file = entry.file_name().to_string_lossy().into_owned();
        if let Some(name) = file.strip_suffix(".toml").filter(|n| !n.starts_with('.')) {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}
