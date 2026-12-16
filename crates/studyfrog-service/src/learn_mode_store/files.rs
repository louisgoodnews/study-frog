//! Reads and writes the learn mode files in the vault's `learn_modes/` folder, with their versions and a stable hash.

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_rehearsal::learn_graph::{LearnGraph, check, reason};

use super::codec::{from_toml, to_toml_at};
use super::schema::{Doc, FOLDER, Layout};

/// The file name a mode of this name is stored under: lower-case letters, digits and dashes.
pub fn file_name(name: &str) -> String {
    let slug: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-');
    format!("{}.toml", if slug.is_empty() { "mode" } else { slug })
}

/// Save a valid graph into the vault's `learn_modes` folder; a graph the rules refuse is not saved.
pub fn save(root: &Path, g: &LearnGraph) -> Result<PathBuf, String> {
    save_laid_out(root, g, &Layout::new())
}

/// Save a valid graph with the canvas layout it was drawn with.
pub fn save_laid_out(root: &Path, g: &LearnGraph, layout: &Layout) -> Result<PathBuf, String> {
    let refusals = check(g);
    if !refusals.is_empty() {
        let why: Vec<String> = refusals.iter().map(reason).collect();
        return Err(format!("not saved: {}", why.join("; ")));
    }
    let dir = root.join(FOLDER);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(file_name(&g.name));
    let version = stored_version(root, &file_name(&g.name)) + 1;
    fs::write(&path, to_toml_at(g, version, layout)?).map_err(|e| e.to_string())?;
    Ok(path)
}

/// The canvas layout stored with a mode (empty for a mode saved without one).
pub fn load_layout(root: &Path, file: &str) -> Layout {
    read_text(root, file)
        .ok()
        .and_then(|t| toml::from_str::<Doc>(&t).ok())
        .map_or_else(Layout::new, |d| d.layout)
}

/// Read the mode stored under `file` (its file name in `learn_modes`).
pub fn load(root: &Path, file: &str) -> Result<LearnGraph, String> {
    let text = fs::read_to_string(root.join(FOLDER).join(file)).map_err(|e| e.to_string())?;
    from_toml(&text)
}

/// The file names of the stored modes, sorted.
pub fn list(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(FOLDER)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".toml"))
        .collect();
    names.sort();
    names
}

/// The version a stored mode has been saved as (1 for the first save; 1 when the file is missing or old).
pub fn stored_version(root: &Path, file: &str) -> u32 {
    fs::read_to_string(root.join(FOLDER).join(file))
        .ok()
        .and_then(|t| toml::from_str::<Doc>(&t).ok())
        .map_or(0, |d| d.version)
}

/// A stable 64-bit FNV-1a hash of a stored mode's text, as 16 hex digits. Unlike `DefaultHasher`, it does not
/// change between Rust releases, so a run's graph can be matched to its file later.
pub fn graph_hash(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The stored text of a mode file, exactly as saved (the snapshot a run keeps).
pub fn read_text(root: &Path, file: &str) -> Result<String, String> {
    fs::read_to_string(root.join(FOLDER).join(file)).map_err(|e| e.to_string())
}
