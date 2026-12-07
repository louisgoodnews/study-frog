//! Rules and the pure decision that applies them to one event.

use tracing::level_filters::LevelFilter;

use crate::scope::{Scope, Site, matches, specificity};

/// One level setting for one scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The scope the level applies to.
    pub scope: Scope,
    /// The most verbose level that passes for events in the scope.
    pub level: LevelFilter,
}

/// Returns the level that applies to the event at `site`.
///
/// The level of the most specific matching rule wins. When two matching rules are equally
/// specific, the one written later wins. When no rule matches, `default` applies.
#[must_use]
pub fn decide(rules: &[Rule], default: LevelFilter, site: &Site<'_>) -> LevelFilter {
    rules
        .iter()
        .filter(|rule| matches(&rule.scope, site))
        .max_by_key(|rule| specificity(&rule.scope))
        .map_or(default, |rule| rule.level)
}

#[cfg(test)]
mod tests;
