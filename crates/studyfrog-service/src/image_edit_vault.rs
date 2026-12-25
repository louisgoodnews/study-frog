//! Saving an edited or annotated vault picture: written as a new file in `assets/`, and the original is not
//! changed or removed.

use std::fs;
use std::path::Path;

use crate::image_edit::{EditOp, apply, apply_marks};
use crate::image_marks::Mark;
use crate::images::{ASSETS_DIR, EXTENSIONS, store_image};
use crate::session::{ServiceError, VaultSession};

/// Edits the vault picture at `rel` (vault-relative, under `assets/`) and stores the result as a new file;
/// returns the new vault-relative path. Refused for paths outside `assets/`, `..` parts and other types.
pub fn edit_picture(session: &VaultSession, rel: &str, op: EditOp) -> Result<String, ServiceError> {
    let (bytes, ext, stem) = load_vault_picture(session, rel)?;
    let edited = apply(&bytes, &ext, op)?;
    store_image(session, &format!("{stem}-edited"), &ext, &edited)
}

/// Burns `marks` into the vault picture at `rel` (vault-relative, under `assets/`) and stores the result as
/// `<base>-marked-<hash>.<ext>`, keeping the original untouched.
pub fn annotate_picture(
    session: &VaultSession,
    rel: &str,
    marks: &[Mark],
) -> Result<String, ServiceError> {
    let (bytes, ext, stem) = load_vault_picture(session, rel)?;
    let marked = apply_marks(&bytes, &ext, marks)?;
    store_image(session, &format!("{stem}-marked"), &ext, &marked)
}

/// Validates `rel` as a vault-relative `assets/` picture path, reads its bytes, and returns
/// `(bytes, lowercase_ext, cleaned_stem)`.
fn load_vault_picture(
    session: &VaultSession,
    rel: &str,
) -> Result<(Vec<u8>, String, String), ServiceError> {
    let prefix = format!("{ASSETS_DIR}/");
    let inside = rel.starts_with(&prefix)
        && !rel.contains('\\')
        && !rel.contains(':')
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
        .map(clean_stem)
        .unwrap_or("picture")
        .to_owned();
    Ok((bytes, ext, stem))
}

/// Strips a trailing `-xxxxxxxx` content hash and any trailing `-edited` or `-marked` suffixes so
/// repeated edits produce `<stem>-edited-<hash>.<ext>` or `<stem>-marked-<hash>.<ext>`.
fn clean_stem(stem: &str) -> &str {
    let mut base = without_content_hash(stem);
    loop {
        let next = base
            .strip_suffix("-edited")
            .or_else(|| base.strip_suffix("-marked"));
        match next {
            Some(rest) if !rest.is_empty() => base = rest,
            _ => return base,
        }
    }
}

/// The name of a stored picture without the `-xxxxxxxx` content hash that `store_image` appends, so the edit is
/// named after the picture (`map-1a2b3c4d` becomes `map`, and the edit is `map-edited-…`).
fn without_content_hash(stem: &str) -> &str {
    match stem.rsplit_once('-') {
        Some((base, hash))
            if !base.is_empty()
                && hash.len() == 8
                && hash.bytes().all(|b| b.is_ascii_hexdigit()) =>
        {
            base
        }
        _ => stem,
    }
}
