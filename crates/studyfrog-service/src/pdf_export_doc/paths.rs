//! Checks that a picture path stays inside the vault, and finds the file it names.

use std::path::Path;

/// Whether a picture path is relative, stays inside the vault, and has no empty, dot or control parts.
fn is_safe_image_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.starts_with('\\')
        && !path.contains('\0')
        && !path.contains(':')
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != ".." && !p.chars().any(char::is_control))
}

/// The vault-relative path of a picture, looked up directly and then in `assets/`, or none when the file is not there.
pub(super) fn resolve_image_file(root: &Path, img_path: &str) -> Option<String> {
    if !is_safe_image_path(img_path) {
        return None;
    }
    let direct = root.join(img_path);
    if direct.is_file() {
        return Some(img_path.to_string());
    }
    if !img_path.starts_with("assets/") {
        let in_assets = root.join("assets").join(img_path);
        if in_assets.is_file() {
            return Some(format!("assets/{img_path}"));
        }
    }
    None
}
