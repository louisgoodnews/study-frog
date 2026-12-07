//! The handle that changes the level rules of a running subscriber.

use std::sync::{Arc, RwLock};

use tracing::level_filters::LevelFilter;

use crate::error::DirectiveError;
use crate::filter::ScopeFilter;
use crate::live::{Shared, read_rules, write_rules};
use crate::parse_directives;
use crate::rule::{Rule, decide};
use crate::scope::Site;

/// Changes the level rules of the subscriber it came from. Clones share the same rules.
#[derive(Clone, Debug)]
pub struct LogHandle {
    /// The rules that the subscriber's layers read.
    pub(crate) shared: Shared,
}

/// Creates a handle that holds `filter`. The subscriber reads the same rules through a
/// [`LiveFilter`](crate::live::LiveFilter) built from `handle.shared`.
#[must_use]
pub fn open(filter: ScopeFilter) -> LogHandle {
    LogHandle {
        shared: Arc::new(RwLock::new(filter)),
    }
}

/// Replaces the rules with those parsed from `text`, such as `info,my_crate::parser=trace`.
/// Events logged after the call follow the new rules. On a parse error nothing changes.
///
/// # Errors
///
/// Returns [`DirectiveError`] when a directive does not parse.
pub fn set_directives(handle: &LogHandle, text: &str) -> Result<(), DirectiveError> {
    let rules = parse_directives(text)?;
    replace_rules(handle, rules);
    Ok(())
}

/// Replaces the scope rules, keeping the default level.
pub fn replace_rules(handle: &LogHandle, rules: Vec<Rule>) {
    write_rules(&handle.shared).rules = rules;
}

/// Returns a copy of the rules now in force, in the order they were written.
#[must_use]
pub fn current_rules(handle: &LogHandle) -> Vec<Rule> {
    read_rules(&handle.shared).rules.clone()
}

/// Returns the level that applies right now to events at `site`.
#[must_use]
pub fn level_for(handle: &LogHandle, site: &Site<'_>) -> LevelFilter {
    let filter = read_rules(&handle.shared);
    decide(&filter.rules, filter.default, site)
}

#[cfg(test)]
mod tests;
