//! File names for new items: a slug from the title, and a name that is not taken yet.

/// File-name friendly form of a title: lowercase letters and digits, other runs become one dash.
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    trimmed
        .chars()
        .take(60)
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
}

/// `base` plus `suffix`, or `base-2`, `base-3`, ... until `exists` says the name is free.
pub(crate) fn unique_name(base: &str, suffix: &str, exists: impl Fn(&str) -> bool) -> String {
    let base = if base.is_empty() { "item" } else { base };
    let first = format!("{base}{suffix}");
    if !exists(&first) {
        return first;
    }
    (2..)
        .map(|n| format!("{base}-{n}{suffix}"))
        .find(|name| !exists(name))
        .unwrap_or(first)
}
