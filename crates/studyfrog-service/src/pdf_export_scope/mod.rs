//! Resolves an export target into an ordered, deduplicated sequence of item UIDs and metadata.

mod resolve;
mod sql;
mod stack;
mod target;

pub use self::resolve::resolve_target_scope;
pub use self::target::TargetScope;
