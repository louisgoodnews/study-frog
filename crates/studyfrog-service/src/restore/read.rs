//! Reads the manifest at the start of a backup, without unpacking it.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use studyfrog_config::backup::{MANIFEST_FILE, Manifest, parse_manifest};

use crate::session::ServiceError;
use crate::tar::{tar_copy, tar_next};

use super::files::io_err;

/// Read what a backup holds without unpacking it.
pub fn read_manifest(archive: &Path) -> Result<Manifest, ServiceError> {
    let mut r = BufReader::new(File::open(archive).map_err(|e| io_err(archive, e))?);
    let corrupt = |why: String| {
        ServiceError::Invalid(format!(
            "{} is not a StudyFrog backup: {why}",
            archive.display()
        ))
    };
    let entry = tar_next(&mut r)
        .map_err(|e| corrupt(e.to_string()))?
        .ok_or_else(|| corrupt("it is empty".to_owned()))?;
    if entry.name != MANIFEST_FILE || entry.size > 64 * 1024 {
        return Err(corrupt("it does not start with a manifest".to_owned()));
    }
    let mut text = Vec::new();
    tar_copy(&mut r, &entry, &mut text).map_err(|e| corrupt(e.to_string()))?;
    let text =
        String::from_utf8(text).map_err(|_| corrupt("the manifest is not text".to_owned()))?;
    parse_manifest(&text)
        .map_err(|e| ServiceError::Invalid(studyfrog_config::error::describe_config_error(&e)))
}
