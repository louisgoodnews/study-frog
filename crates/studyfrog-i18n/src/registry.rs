//! The key registry: every key, its English text and the area it belongs to. Tests check it
//! against the English catalogue.

/// One translatable message: its key, the English text and the screen area that owns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEntry {
    /// The Fluent message id, for example `common-ok`.
    pub key: &'static str,
    /// The English text, which must equal the value in `locales/en/`.
    pub english: &'static str,
    /// The area (one `.ftl` file per area), for example `common`.
    pub area: &'static str,
}

/// Every key of the English catalogue.
pub const KEYS: &[KeyEntry] = &[
    KeyEntry {
        key: "app-name",
        english: "StudyFrog",
        area: "common",
    },
    KeyEntry {
        key: "common-ok",
        english: "OK",
        area: "common",
    },
    KeyEntry {
        key: "common-cancel",
        english: "Cancel",
        area: "common",
    },
    KeyEntry {
        key: "common-greeting",
        english: "Hello, { $name }!",
        area: "common",
    },
    KeyEntry {
        key: "settings-language-title",
        english: "Language",
        area: "common",
    },
    KeyEntry {
        key: "settings-language-auto",
        english: "Follow the system language",
        area: "common",
    },
];
