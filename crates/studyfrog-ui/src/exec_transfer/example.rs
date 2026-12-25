//! Writing a sample file for the user, into a folder they chose or their Documents or home folder.
use std::fs;
use std::path::Path;

use crate::view::help::tr;

/// Write a sample file into `folder`, or the user's Documents folder, or the home folder.
pub(super) fn save_example(folder: &str, file: &str, text: &str) -> Result<String, String> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let documents = home.as_ref().map(|h| h.join("Documents"));
    let dir = [Some(Path::new(folder).to_path_buf()), documents, home]
        .into_iter()
        .flatten()
        .find(|d| !d.as_os_str().is_empty() && d.is_dir())
        .ok_or_else(|| tr("ui-exec-example-no-dir"))?;
    let target = dir.join(file);
    fs::write(&target, text).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(target.display().to_string())
}
