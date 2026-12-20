//! Saving an edited vault picture: the edit is written as a new file in `assets/`, and the original is not
//! changed or removed.

use std::fs;
use std::path::Path;

use crate::image_edit::{EditOp, apply};
use crate::images::{ASSETS_DIR, EXTENSIONS, store_image};
use crate::session::{ServiceError, VaultSession};

/// Edits the vault picture at `rel` (vault-relative, under `assets/`) and stores the result as a new file;
/// returns the new vault-relative path. Refused for paths outside `assets/`, `..` parts and other types.
pub fn edit_picture(session: &VaultSession, rel: &str, op: EditOp) -> Result<String, ServiceError> {
    let prefix = format!("{ASSETS_DIR}/");
    let inside = rel.starts_with(&prefix)
        && !rel
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..");
    let path = Path::new(rel);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|e| EXTENSIONS.contains(&e.as_str()));
    let (true, Some(ext)) = (inside, ext) else {
        return Err(ServiceError::Invalid(
            "only pictures in the vault's assets folder can be edited".to_owned(),
        ));
    };
    let source = session.root.join(rel);
    let bytes =
        fs::read(&source).map_err(|e| ServiceError::Io(format!("{}: {e}", source.display())))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("picture");
    let edited = apply(&bytes, &ext, op)?;
    store_image(session, &format!("{stem}-edited"), &ext, &edited)
}
