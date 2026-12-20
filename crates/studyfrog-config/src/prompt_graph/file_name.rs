//! The file a saved prompt graph is kept in: its name as a file name, checked for what a file name cannot hold on
//! every platform. Pure; no file access.

/// The longest prompt name, in characters.
pub const NAME_MAX: usize = 100;

/// Whether a prompt name can be a file name on every platform: non-empty, at most [`NAME_MAX`] characters, no control
/// character and none of `/ \ : * ? " < > |`, no leading dot, and no space or dot at either end.
pub fn valid_name(name: &str) -> bool {
    let bad_char = |c: char| c.is_control() || "/\\:*?\"<>|".contains(c);
    !name.is_empty()
        && name.chars().count() <= NAME_MAX
        && name.trim() == name
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.chars().any(bad_char)
}

/// The file name of a prompt named `name` with `extension` (`toml` or `md`), if the name is valid.
pub fn file_name_for(name: &str, extension: &str) -> Option<String> {
    valid_name(name).then(|| format!("{name}.{extension}"))
}
