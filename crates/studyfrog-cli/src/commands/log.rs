//! The `log` command group: explain directives and read log files.

use std::path::Path;

use serde_json::{Value, json};
use studyfrog_logging::{Rule, Scope, parse_directives};

use crate::error::{CommandError, command_error};
use crate::format::{Outcome, outcome};

/// Runs `log parse <directives>`: prints one line per rule.
///
/// # Errors
///
/// Returns [`CommandError`] when the directives do not parse.
pub fn parse(text: &str) -> Result<Outcome, CommandError> {
    let rules = parse_directives(text).map_err(|error| command_error(error.to_string()))?;
    let lines: Vec<String> = rules.iter().map(describe_rule).collect();
    let data = Value::Array(rules.iter().map(rule_value).collect());
    Ok(outcome(lines.join("\n"), data))
}

/// Runs `log tail <file>`: prints the last `count` lines of the file.
///
/// # Errors
///
/// Returns [`CommandError`] when the file cannot be read.
pub fn tail(path: &Path, count: usize) -> Result<Outcome, CommandError> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| command_error(format!("{}: {error}", path.display())))?;
    let lines = last_lines(&text, count);
    Ok(outcome(lines.join("\n"), json!(lines)))
}

/// Returns the last `count` lines of `text`, or all of them when there are fewer.
#[must_use]
pub fn last_lines(text: &str, count: usize) -> Vec<&str> {
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(count)..].to_vec()
}

/// Describes a scope in words: `application`, `crate my_crate`, `module a::b` or `file src/x.rs`.
#[must_use]
pub fn describe_scope(scope: &Scope) -> String {
    match scope {
        Scope::Application => "application".to_string(),
        Scope::Crate(name) => format!("crate {name}"),
        Scope::Module(path) => format!("module {path}"),
        Scope::File(path) => format!("file {path}"),
    }
}

/// Describes a rule in one line: `crate my_crate -> DEBUG`.
#[must_use]
pub fn describe_rule(rule: &Rule) -> String {
    format!("{} -> {}", describe_scope(&rule.scope), rule.level)
}

/// Returns a rule as a JSON object with its scope and level.
#[must_use]
pub fn rule_value(rule: &Rule) -> Value {
    json!({ "scope": describe_scope(&rule.scope), "level": rule.level.to_string() })
}

#[cfg(test)]
mod tests;
