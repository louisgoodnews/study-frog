//! ScriptStudio files: opening and saving scripts, and finding the scripts of a vault and of the application.

use std::path::{Path, PathBuf};

use super::StudioState;
use super::tabs::{active_tab_mut, tab_new};

/// Open a script from path or switch to it if already open.
pub fn open_script(s: &mut StudioState, path: &Path, content: &str) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("script.frog")
        .to_string();

    for (i, tab) in s.tabs.iter().enumerate() {
        if tab.path.as_deref() == Some(path) {
            s.active_tab = i;
            return;
        }
    }

    s.tabs
        .push(tab_new(name, content, Some(path.to_path_buf())));
    s.active_tab = s.tabs.len().saturating_sub(1);
}

/// Save active script to its existing path or vault's `.studyfrog/scripts/`.
pub fn save_active_script(
    s: &mut StudioState,
    vault_root: Option<&Path>,
) -> Result<PathBuf, String> {
    let tab = active_tab_mut(s).ok_or_else(|| "no open tab to save".to_string())?;

    let target = match &tab.path {
        Some(p) => p.clone(),
        None => {
            let base = vault_root
                .map(|v| v.join(".studyfrog").join("scripts"))
                .unwrap_or_else(|| PathBuf::from("scripts"));
            std::fs::create_dir_all(&base)
                .map_err(|e| format!("cannot create scripts directory: {e}"))?;
            base.join(&tab.name)
        }
    };

    std::fs::write(&target, &tab.content)
        .map_err(|e| format!("cannot write file {}: {e}", target.display()))?;

    tab.path = Some(target.clone());
    tab.dirty = false;
    Ok(target)
}

/// Resolve the application-level scripts folder from environment or user home.
pub fn resolve_app_scripts() -> Option<PathBuf> {
    let own = std::env::var(studyfrog_config::paths::HOME_ENV).ok();
    let data = std::env::var("XDG_DATA_HOME").ok();
    let home = std::env::var("HOME").ok();
    let root = studyfrog_config::paths::app_home(own.as_deref(), data.as_deref(), home.as_deref())?;
    Some(studyfrog_config::paths::app_paths(&root).scripts)
}

/// Discover all scripts in vault `.studyfrog/scripts/` and application scripts folder.
pub fn discover_scripts(vault_root: Option<&Path>, app_scripts: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();

    let mut scan_dir = |dir: &Path| {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                    if ext == "frog" || ext == "py" || ext == "sh" {
                        out.push(p);
                    }
                }
            }
        }
    };

    if let Some(vault) = vault_root {
        scan_dir(&vault.join(".studyfrog").join("scripts"));
    }
    scan_dir(app_scripts);

    out.sort();
    out.dedup();
    out
}
