//! The language to ask for: the `language` setting, or the operating system's locale when it is `auto`.

/// The setting that follows the operating system's locale.
pub const AUTO: &str = "auto";

/// The tag to negotiate: `setting` when it names a language, else the OS locale as a tag, else English.
pub fn requested_tag(setting: &str, os_locale: Option<&str>) -> String {
    if setting != AUTO {
        return setting.to_owned();
    }
    os_locale
        .and_then(normalise_locale)
        .unwrap_or_else(|| "en".to_owned())
}

/// An OS locale such as `de_DE.UTF-8` or `de_AT@euro` as a language tag (`de-DE`, `de-AT`).
/// `C` and `POSIX` name no language, so they give `None`.
pub fn normalise_locale(raw: &str) -> Option<String> {
    let base = raw.split(['.', '@']).next()?.trim();
    let tag = base.replace('_', "-");
    if tag.is_empty() || tag == "C" || tag == "POSIX" {
        return None;
    }
    Some(tag)
}
