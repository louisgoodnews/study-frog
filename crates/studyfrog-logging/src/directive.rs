//! Parsing of level directives such as `info,my_crate::parser=debug,src/x.rs=trace`.

use tracing::level_filters::LevelFilter;

use crate::error::DirectiveError;
use crate::level::parse_level;
use crate::rule::Rule;
use crate::scope::Scope;

/// Parses a comma-separated list of directives into rules.
///
/// A bare level sets the application scope. `file:<path>=<level>`, or a target that ends in `.rs` or contains a `/`, sets a file scope, a target
/// that contains `::` sets a module scope, and any other `<target>=<level>` sets a crate scope.
/// Hyphens in crate names become underscores, to match the names Rust uses.
///
/// # Errors
///
/// Returns [`DirectiveError`] when a target is empty or a level name is unknown.
pub fn parse_directives(text: &str) -> Result<Vec<Rule>, DirectiveError> {
    text.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(parse_one)
        .collect()
}

/// Parses one directive: a bare level, or `target=level`.
fn parse_one(part: &str) -> Result<Rule, DirectiveError> {
    match part.split_once('=') {
        None => Ok(Rule {
            scope: Scope::Application,
            level: level_of(part)?,
        }),
        Some((target, level)) => Ok(Rule {
            scope: scope_of(target.trim())?,
            level: level_of(level.trim())?,
        }),
    }
}

/// Classifies a target as a file, module or crate scope.
fn scope_of(target: &str) -> Result<Scope, DirectiveError> {
    if let Some(path) = target.strip_prefix("file:") {
        return match path.is_empty() {
            true => Err(DirectiveError::EmptyTarget),
            false => Ok(Scope::File(path.to_string())),
        };
    }
    match target {
        "" => Err(DirectiveError::EmptyTarget),
        _ if target.ends_with(".rs") || target.contains('/') => Ok(Scope::File(target.to_string())),
        _ if target.contains("::") => Ok(Scope::Module(target.to_string())),
        _ => Ok(Scope::Crate(target.replace('-', "_"))),
    }
}

/// Parses a level name, or reports it as unknown.
fn level_of(text: &str) -> Result<LevelFilter, DirectiveError> {
    parse_level(text).ok_or_else(|| DirectiveError::UnknownLevel(text.to_string()))
}

#[cfg(test)]
mod tests;
