//! The library search path a runtime process gets (STORY-0325, ADR 0016). Windows finds DLLs on `PATH`; Linux finds
//! shared objects on `LD_LIBRARY_PATH`. The runtime's folders go in front of the variable's current value, never in place of it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The variable that carries the library search path: `PATH` on Windows, `LD_LIBRARY_PATH` elsewhere.
pub fn library_var(windows: bool) -> &'static str {
    if windows { "PATH" } else { "LD_LIBRARY_PATH" }
}

/// The folders a run needs on its library path: the folder of its program, then its `lib` folder. Empty paths are skipped.
pub fn library_dirs(binary: &Path, lib_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(parent) = binary.parent().filter(|p| !p.as_os_str().is_empty()) {
        dirs.push(parent.to_path_buf());
    }
    if !lib_dir.as_os_str().is_empty() {
        dirs.push(lib_dir.to_path_buf());
    }
    dirs
}

/// The value of the library variable: `dirs` first, then the `existing` value when it is not empty, joined with the
/// platform's separator (`;` on Windows, `:` elsewhere).
pub fn library_value(dirs: &[PathBuf], existing: Option<&OsStr>, windows: bool) -> OsString {
    let mut parts: Vec<OsString> = dirs.iter().map(|d| d.as_os_str().to_os_string()).collect();
    if let Some(old) = existing.filter(|v| !v.is_empty()) {
        parts.push(old.to_os_string());
    }
    let sep = if windows { ";" } else { ":" };
    let mut value = OsString::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            value.push(sep);
        }
        value.push(part);
    }
    value
}

/// Sets the library variable of `cmd` for a run of `binary`, built from `binary`'s folder, `lib_dir` and the current value.
pub fn set_library_path(cmd: &mut Command, binary: &Path, lib_dir: &Path) {
    let windows = cfg!(windows);
    let var = library_var(windows);
    let existing = std::env::var_os(var);
    let value = library_value(&library_dirs(binary, lib_dir), existing.as_deref(), windows);
    cmd.env(var, value);
}
