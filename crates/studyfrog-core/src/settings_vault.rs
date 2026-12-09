//! Opening a vault in the per-user settings: it becomes the current one and moves to the front of the recent list.

use crate::settings::{AppSettings, MAX_RECENT_VAULTS};

/// `settings` after opening `path`: it becomes the current vault and moves to the front of the recent list.
pub fn with_opened_vault(settings: &AppSettings, path: &str) -> AppSettings {
    let mut recent: Vec<String> = std::iter::once(path.to_owned())
        .chain(
            settings
                .recent
                .iter()
                .filter(|p| p.as_str() != path)
                .cloned(),
        )
        .collect();
    recent.truncate(MAX_RECENT_VAULTS);
    AppSettings {
        vault: Some(path.to_owned()),
        recent,
        ..settings.clone()
    }
}
