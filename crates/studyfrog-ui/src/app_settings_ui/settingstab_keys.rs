use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use super::SettingsTab;

/// The settings tabs, each with its tab, its stored key and its Fluent label key.
pub(super) const KEYS: [(SettingsTab, &str, &str); 9] = [
    (SettingsTab::General, "general", "ui-settings-tab-general"),
    (
        SettingsTab::Appearance,
        "appearance",
        "ui-misc-menu-appearance",
    ),
    (SettingsTab::Study, "study", "ui-settings-tab-study"),
    (
        SettingsTab::Rehearsal,
        "rehearsal",
        "ui-settings-tab-rehearsal",
    ),
    (SettingsTab::Answers, "answers", "ui-settings-tab-answers"),
    (SettingsTab::Diary, "diary", "ui-settings-tab-diary"),
    (
        SettingsTab::Notifications,
        "notifications",
        "shell-notifications-hint",
    ),
    (SettingsTab::Data, "data", "ui-settings-tab-data"),
    (
        SettingsTab::Subjects,
        "subjects",
        "ui-modals-subjects-heading",
    ),
];

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
pub(super) fn intern_static(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut set = CACHE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}
