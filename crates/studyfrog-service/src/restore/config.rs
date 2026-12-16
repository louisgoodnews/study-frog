//! Restores the settings, the providers and the keys; the current files are kept beside them.

use std::fs;
use std::path::Path;

use studyfrog_config::app::{APP_CONFIG_FILE, parse_app_settings, render_app_settings};
use studyfrog_core::settings::with_opened_vault;

use crate::backup::{SECRETS_FILE, set_private};
use crate::session::ServiceError;
use crate::tar::{TarEntry, tar_copy};

use super::entries::{PROVIDERS_ENTRY, SETTINGS_ENTRY};
use super::files::io_err;
use super::report::RestoreReport;

/// Restores one config file of the backup, keeping the current file beside it when there is one.
pub(super) fn restore_config_file(
    r: &mut impl std::io::Read,
    entry: &TarEntry,
    config_dir: Option<&Path>,
    target: &Path,
    report: &mut RestoreReport,
) -> Result<(), ServiceError> {
    let is_settings = entry.name == SETTINGS_ENTRY;
    let Some(dir) = config_dir else {
        return tar_copy(r, entry, &mut std::io::sink())
            .map_err(|e| ServiceError::Invalid(format!("the backup is damaged: {e}")));
    };
    let mut text = Vec::new();
    tar_copy(r, entry, &mut text)
        .map_err(|e| ServiceError::Invalid(format!("the backup is damaged: {e}")))?;
    let is_providers = entry.name == PROVIDERS_ENTRY;
    let file = dir.join(match (is_settings, is_providers) {
        (true, _) => APP_CONFIG_FILE,
        (_, true) => "providers.toml",
        _ => SECRETS_FILE,
    });
    fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    if file.exists() {
        let kept = file.with_extension("toml.before-restore");
        fs::copy(&file, &kept).map_err(|e| io_err(&kept, e))?;
    }
    let content = if is_settings {
        settings_for(&text, target)?
    } else {
        text
    };
    fs::write(&file, content).map_err(|e| io_err(&file, e))?;
    if is_settings || is_providers {
        report.settings_restored = true;
    } else {
        set_private(&file)?;
        report.keys_restored = true;
    }
    Ok(())
}

/// The settings of the backup, with the restored vault as the current one.
fn settings_for(text: &[u8], target: &Path) -> Result<Vec<u8>, ServiceError> {
    let text = String::from_utf8_lossy(text);
    let settings = parse_app_settings(&text).map_err(|e| {
        ServiceError::Invalid(format!(
            "the settings in the backup: {}",
            studyfrog_config::error::describe_config_error(&e)
        ))
    })?;
    Ok(
        render_app_settings(&with_opened_vault(&settings, &target.display().to_string()))
            .into_bytes(),
    )
}
