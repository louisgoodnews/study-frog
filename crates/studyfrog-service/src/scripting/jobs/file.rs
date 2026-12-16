//! Reads and writes `scripts.toml` in the scripts folder, and lists the scripts that can be run by hand.

use std::fs;
use std::path::Path;

use crate::scripting::config::{CONFIG_FILE, ScriptsConfig, parse_scripts_toml, safe_script_path};

use super::row::JobRow;
use super::serialize::to_text;

/// The configuration as the file has it now (errors included).
pub fn read_config(scripts: &Path, events: &[&str]) -> ScriptsConfig {
    match fs::read_to_string(scripts.join(CONFIG_FILE)) {
        Ok(text) => parse_scripts_toml(&text, events),
        Err(_) => parse_scripts_toml("", events),
    }
}

/// Write the jobs to `scripts.toml`, but only when the text reads back with no errors (the file is replaced
/// whole, through a temporary file, so a failed write leaves the old one).
pub fn save(scripts: &Path, rows: &[JobRow], python: &str, events: &[&str]) -> Result<(), String> {
    let text = to_text(rows, python)?;
    let check = parse_scripts_toml(&text, events);
    if !check.errors.is_empty() {
        return Err(check.errors.join("; "));
    }
    fs::create_dir_all(scripts).map_err(|e| e.to_string())?;
    let target = scripts.join(CONFIG_FILE);
    let tmp = scripts.join(format!("{CONFIG_FILE}.tmp"));
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &target).map_err(|e| e.to_string())
}

/// The script files in the scripts folder that could be run by hand, sorted.
pub fn scripts_available(scripts: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(scripts) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != CONFIG_FILE && safe_script_path(n))
        .collect();
    names.sort();
    names
}
