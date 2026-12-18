//! Looking for what the user could import: Obsidian vaults (from Obsidian's own list of vaults), Anki packages
//! (`.apkg` files in the usual folders) and Anki profiles. Read-only: a name, a path and a count, nothing more.
//! The directories are passed in, so this stays pure.

use std::fs;
use std::path::{Path, PathBuf};

/// What was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundKind {
    /// A folder of Markdown files Obsidian keeps; it can be imported as it is.
    ObsidianVault,
    /// An `.apkg` file; it can be imported as it is.
    AnkiPackage,
    /// An Anki profile: its data is not read directly, the user exports a package from Anki.
    AnkiProfile,
}

/// One suggestion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// What it is.
    pub kind: FoundKind,
    /// Its name.
    pub name: String,
    /// The file or folder (for a profile: the profile's folder).
    pub path: String,
    /// A count or size in words.
    pub detail: String,
}

/// Most suggestions returned.
pub const MAX_FOUND: usize = 30;
/// Most Markdown files counted in one vault (the count says "more than" beyond it).
pub const COUNT_CAP: usize = 5000;
/// Folders under the home folder searched for `.apkg` files (top level only).
pub const PACKAGE_FOLDERS: [&str; 3] = ["Downloads", "Documents", "Desktop"];

/// Where the directories of the user are.
#[derive(Debug, Clone)]
pub struct Places {
    /// The home folder.
    pub home: PathBuf,
    /// `$XDG_DATA_HOME`, else `~/.local/share`.
    pub data: PathBuf,
    /// `$XDG_CONFIG_HOME`, else `~/.config`.
    pub config: PathBuf,
}

/// The places of the user from the home folder and the two XDG variables (empty or relative ones are ignored).
pub fn places(home: &Path, xdg_data: Option<&str>, xdg_config: Option<&str>) -> Places {
    let pick = |v: Option<&str>, fallback: &str| {
        v.map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(fallback))
    };
    Places {
        home: home.to_path_buf(),
        data: pick(xdg_data, ".local/share"),
        config: pick(xdg_config, ".config"),
    }
}

/// Counts the Markdown files under a folder into the given counter.
fn count_markdown(dir: &Path, n: &mut usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.filter_map(Result::ok) {
        if *n > COUNT_CAP {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(kind) = e.file_type() else { continue };
        if name.starts_with('.') || kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            count_markdown(&e.path(), n);
        } else if name.to_lowercase().ends_with(".md") {
            *n += 1;
        }
    }
}

/// The vault folder paths listed in a config file, or none when the file cannot be read.
fn vault_paths(config_file: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(config_file) else {
        return Vec::new();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    v.get("vaults")
        .and_then(|v| v.as_object())
        .into_iter()
        .flatten()
        .filter_map(|(_, vault)| vault.get("path")?.as_str().map(str::to_owned))
        .collect()
}

mod finders;
pub use finders::*;
