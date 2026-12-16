//! Unpacks a backup into a new folder, and passes the settings and keys to the config restore.

use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

use studyfrog_config::backup::{MANIFEST_FILE, Manifest};

use crate::session::ServiceError;
use crate::tar::{tar_copy, tar_next};

use super::config::restore_config_file;
use super::entries::{
    DATABASE_ENTRY, INDEX_DIR, KEYS_ENTRY, PROVIDERS_ENTRY, SETTINGS_ENTRY, VAULT_PREFIX,
};
use super::files::{extract, io_err, safe_relative};
use super::read::read_manifest;
use super::report::RestoreReport;

/// Unpack a backup into `target`, a folder that does not exist yet or is empty. With `config_dir` set,
/// the settings (and keys) in the backup replace the current ones, which are kept next to them.
pub fn restore_backup(
    archive: &Path,
    target: &Path,
    config_dir: Option<&Path>,
) -> Result<RestoreReport, ServiceError> {
    let manifest = read_manifest(archive)?;
    if target.exists()
        && fs::read_dir(target)
            .map_err(|e| io_err(target, e))?
            .next()
            .is_some()
    {
        return Err(ServiceError::Invalid(format!(
            "{} is not empty; choose a new or empty folder",
            target.display()
        )));
    }
    fs::create_dir_all(target).map_err(|e| io_err(target, e))?;
    let result = unpack(archive, target, config_dir, &manifest);
    if result.is_err() {
        let _ = fs::remove_dir_all(target);
    }
    result
}

/// Walks the archive once: writes the vault files, the database and the config, and checks the count.
fn unpack(
    archive: &Path,
    target: &Path,
    config_dir: Option<&Path>,
    manifest: &Manifest,
) -> Result<RestoreReport, ServiceError> {
    let mut r = BufReader::new(File::open(archive).map_err(|e| io_err(archive, e))?);
    let bad = |e: std::io::Error| ServiceError::Invalid(format!("the backup is damaged: {e}"));
    let mut report = RestoreReport {
        vault: target.to_owned(),
        files: 0,
        settings_restored: false,
        keys_restored: false,
    };
    let mut database = false;
    while let Some(entry) = tar_next(&mut r).map_err(bad)? {
        if entry.name == MANIFEST_FILE {
            tar_copy(&mut r, &entry, &mut std::io::sink()).map_err(bad)?;
        } else if entry.name == DATABASE_ENTRY {
            extract(&mut r, &entry, &target.join(INDEX_DIR).join("index.sqlite"))?;
            database = true;
        } else if let Some(rel) = entry.name.strip_prefix(VAULT_PREFIX) {
            let rel = safe_relative(rel).ok_or_else(|| {
                ServiceError::Invalid(format!("the backup holds an unsafe path: {}", entry.name))
            })?;
            extract(&mut r, &entry, &target.join(rel))?;
            report.files += 1;
        } else if [SETTINGS_ENTRY, KEYS_ENTRY, PROVIDERS_ENTRY].contains(&entry.name.as_str()) {
            restore_config_file(&mut r, &entry, config_dir, target, &mut report)?;
        } else {
            tar_copy(&mut r, &entry, &mut std::io::sink()).map_err(bad)?;
        }
    }
    if !database || report.files != manifest.files {
        return Err(ServiceError::Invalid("the backup is incomplete".to_owned()));
    }
    Ok(report)
}
