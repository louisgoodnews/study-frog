//! The `completions` command: a shell completion script generated from the command definitions.

use clap::CommandFactory;
use clap_complete::{Shell, generate};
use serde_json::json;

use crate::args::Cli;
use crate::format::{Outcome, outcome};

/// The name of the installed binary, as completion scripts must call it.
pub const BIN_NAME: &str = "studyfrog";

/// Returns the completion script for `shell`, generated from the command definitions.
#[must_use]
pub fn script(shell: Shell) -> Outcome {
    let mut buffer = Vec::new();
    generate(shell, &mut Cli::command(), BIN_NAME, &mut buffer);
    let text = String::from_utf8_lossy(&buffer).into_owned();
    outcome(
        text.clone(),
        json!({ "shell": shell.to_string(), "script": text }),
    )
}

#[cfg(test)]
mod tests;
