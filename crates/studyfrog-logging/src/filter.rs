//! A `tracing` filter that applies the scope rules to each event.

use tracing::level_filters::LevelFilter;
use tracing::{Metadata, Subscriber};
use tracing_subscriber::layer::{Context, Filter};

use crate::rule::{Rule, decide};
use crate::scope::Site;

/// The rules and the default level, applied to every event that a layer sees.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeFilter {
    /// Level rules, in the order they were written.
    pub rules: Vec<Rule>,
    /// The level used when no rule matches.
    pub default: LevelFilter,
}

impl<S: Subscriber> Filter<S> for ScopeFilter {
    fn enabled(&self, meta: &Metadata<'_>, _cx: &Context<'_, S>) -> bool {
        let decided = decide(&self.rules, self.default, &site_of(meta));
        *meta.level() <= decided
    }
}

/// Reads the module path and file of an event into a [`Site`].
#[must_use]
pub fn site_of<'a>(meta: &'a Metadata<'_>) -> Site<'a> {
    Site {
        module: meta.module_path(),
        file: meta.file(),
    }
}
