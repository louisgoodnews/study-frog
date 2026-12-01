//! The strokes written on a PDF: read and written as a plain-text file next to it. The PDF itself is
//! never touched; the file records the SHA-256 of the PDF it was written on.

use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};
use studyfrog_config::error::describe_config_error;
use studyfrog_config::pdf_ink::{InkFile, Stroke, ink_path, parse_ink, render_ink};

use crate::pdf_marks::checked;
use crate::session::{ServiceError, VaultSession};

/// The strokes of a PDF; none when it has no ink file. A damaged file is an error that names the line.
pub fn load_ink(session: &VaultSession, rel: &str) -> Result<Vec<Stroke>, ServiceError> {
    checked(rel)?;
    let path = session.root.join(ink_path(rel));
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(ServiceError::Io(format!("cannot read the ink: {e}"))),
    };
    parse_ink(&text).map(|file| file.strokes).map_err(|e| {
        ServiceError::Invalid(format!(
            "the ink file {} cannot be used: {}",
            ink_path(rel),
            describe_config_error(&e)
        ))
    })
}

/// SHA-256 of a file's bytes, in lower-case hex.
fn sha256_hex(path: &Path) -> Result<String, ServiceError> {
    let bytes =
        fs::read(path).map_err(|e| ServiceError::Io(format!("cannot read the PDF: {e}")))?;
    Ok(Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Remove the ink file of a PDF; a missing file is not an error.
fn remove(target: &Path) -> Result<(), ServiceError> {
    match fs::remove_file(target) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(ServiceError::Io(format!("cannot remove the ink: {e}"))),
    }
}

/// Write the strokes of a PDF atomically (temp file, then rename), or remove its ink file when no stroke
/// is left. `pages` is the page count of the PDF.
pub fn save_ink(
    session: &VaultSession,
    rel: &str,
    strokes: &[Stroke],
    pages: usize,
) -> Result<(), ServiceError> {
    checked(rel)?;
    let target = session.root.join(ink_path(rel));
    if strokes.is_empty() {
        return remove(&target);
    }
    let file = InkFile {
        pdf_sha256: sha256_hex(&session.root.join(rel))?,
        pdf_pages: pages,
        strokes: strokes.to_vec(),
    };
    let temp = target.with_extension("toml.tmp");
    fs::write(&temp, render_ink(&file))
        .and_then(|()| fs::rename(&temp, &target))
        .map_err(|e| ServiceError::Io(format!("cannot save the ink: {e}")))
}
