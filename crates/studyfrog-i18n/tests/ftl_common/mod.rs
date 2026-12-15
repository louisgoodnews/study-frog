//! Shared helpers for the `.ftl` tests: the locale files on disk and the messages in them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Every `.ftl` file under `locales/<language>/`, as `(language, path)`, sorted.
pub fn locale_files() -> Vec<(String, PathBuf)> {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| {
        std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").to_owned())
            .to_owned()
    }))
    .join("locales");
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("locales directory: {e}"))
        .flatten()
        .flat_map(|dir| ftl_in(&dir.path()))
        .collect();
    found.sort();
    found
}

/// The `.ftl` files directly inside one language directory, tagged with its name.
fn ftl_in(dir: &Path) -> Vec<(String, PathBuf)> {
    let language = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "ftl"))
        .map(|path| (language.clone(), path))
        .collect()
}

/// The `(message id, raw value)` pairs of a `.ftl` source: one per `id = value` line at column 0.
/// Comments, terms (`-id`), attributes and continuation lines are not messages.
pub fn messages(source: &str) -> Vec<(String, String)> {
    source.lines().filter_map(message).collect()
}

/// One line as a message, or `None` when it is not a `id = value` line.
fn message(line: &str) -> Option<(String, String)> {
    if !line.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let (id, value) = line.split_once('=')?;
    Some((id.trim_end().to_owned(), value.trim().to_owned()))
}

/// The names of the `$variables` a message value uses, sorted and without duplicates.
pub fn variables(value: &str) -> BTreeSet<String> {
    value
        .split('$')
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}
