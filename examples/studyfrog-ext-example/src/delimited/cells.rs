//! Cell cleanup: line breaks written as markup or escapes, and the tag lists in a cell.

/// Trim a cell and turn its line-break markup and escapes into newlines.
pub(super) fn clean(field: &str) -> String {
    let mut s = field.trim().replace("\\r\\n", "\n").replace("\\n", "\n");
    for br in ["<br>", "<br/>", "<br />", "<BR>", "<BR/>", "<BR />"] {
        s = s.replace(br, "\n");
    }
    s.trim().to_owned()
}

/// Split a tag cell on `;` when it has one, otherwise on whitespace.
pub(super) fn parse_tags(raw: &str) -> Vec<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        Vec::new()
    } else if raw.contains(';') {
        raw.split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    } else {
        raw.split_whitespace().map(str::to_owned).collect()
    }
}
