//! Structured logging to the console and to rolling files, configurable per source file, module,
//! crate and application.
//!
//! The crate is built on `tracing`. Its own contribution is the scope model: a list of [`Rule`]s
//! decides the level of each event, and the most specific matching scope wins. The choice of base
//! is recorded in `docs/decisions/DEC-0023-adopt-the-template-standard-crates.md`.

#![forbid(unsafe_code)]

mod config;
mod context;
mod directive;
mod error;
mod filter;
mod handle;
mod level;
mod live;
mod recent;
mod redact;
mod rule;
mod scope;
mod setup;
mod sink;

pub use config::{FileConfig, Format, LogConfig, Rotation, apply_env_value};
pub use context::{command_span, request_span};
pub use directive::parse_directives;
pub use error::{DirectiveError, InitError};
pub use filter::ScopeFilter;
pub use handle::{LogHandle, current_rules, level_for, open, replace_rules, set_directives};
pub use level::parse_level;
pub use live::LiveFilter;
pub use recent::{RECENT_LINES, RecentLayer, event_line, recent_lines, remember};
pub use redact::{PLACEHOLDER, Redacted};
pub use rule::{Rule, decide};
pub use scope::{Scope, Site, matches, specificity};
pub use setup::{Guard, init};
pub use tracing::level_filters::LevelFilter;
pub use tracing::{
    Level, Span, debug, debug_span, error, error_span, info, info_span, span, trace, trace_span,
    warn, warn_span,
};
