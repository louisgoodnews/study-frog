//! Scopes: the places a rule can apply to, and whether an event belongs to one.

/// Where a rule applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every event.
    Application,
    /// Events from one crate, by its name with underscores, for example `my_crate`.
    Crate(String),
    /// Events from one module and its children, for example `my_crate::parser`.
    Module(String),
    /// Events from one source file, matched on the end of its path, for example
    /// `src/parser/tokens.rs`.
    File(String),
}

/// Where an event was emitted: its module path and its source file, when known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site<'a> {
    /// The module path, such as `my_crate::parser::tokens`.
    pub module: Option<&'a str>,
    /// The source file, such as `crates/my_crate/src/parser/tokens.rs`.
    pub file: Option<&'a str>,
}

/// Returns true when an event at `site` belongs to `scope`.
#[must_use]
pub fn matches(scope: &Scope, site: &Site<'_>) -> bool {
    match scope {
        Scope::Application => true,
        Scope::Crate(name) => site
            .module
            .is_some_and(|path| crate_of(path) == name.as_str()),
        Scope::Module(prefix) => site.module.is_some_and(|path| is_within(path, prefix)),
        Scope::File(suffix) => site.file.is_some_and(|file| ends_with_path(file, suffix)),
    }
}

/// Ranks scopes. A larger value is more specific: a file beats a module, a module beats a crate,
/// and a crate beats the application. Between two scopes of the same kind, the longer name wins.
#[must_use]
pub fn specificity(scope: &Scope) -> (u8, usize) {
    match scope {
        Scope::Application => (0, 0),
        Scope::Crate(name) => (1, name.len()),
        Scope::Module(path) => (2, path.len()),
        Scope::File(path) => (3, path.len()),
    }
}

/// Returns the crate name at the start of a module path.
fn crate_of(path: &str) -> &str {
    path.split("::").next().unwrap_or(path)
}

/// Returns true when `path` equals `prefix` or is a module inside it.
fn is_within(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with("::"))
}

/// Returns true when `file` ends with `suffix` at a path boundary.
fn ends_with_path(file: &str, suffix: &str) -> bool {
    file == suffix
        || file
            .strip_suffix(suffix)
            .is_some_and(|head| head.ends_with('/'))
}

#[cfg(test)]
mod tests;
