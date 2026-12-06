//! Header detection: finding the front, back, title and tags columns in a first row.

/// Column indexes of the fields a card is made from.
pub(super) struct Mapping {
    /// Column of the front text.
    pub(super) front: usize,
    /// Column of the back text.
    pub(super) back: usize,
    /// Column of the title, if the file has one.
    pub(super) title: Option<usize>,
    /// Column of the tags, if the file has one.
    pub(super) tags: Option<usize>,
}

/// Map a first row to its columns when it is a header. Returns `None` for a headerless row, and
/// an error when the row names a prompt-style column but has no front and back.
pub(super) fn detect_header(row: &[String]) -> Result<Option<Mapping>, String> {
    const FRONT: &[&str] = &["front", "question", "prompt", "term", "q"];
    const BACK: &[&str] = &["back", "answer", "definition", "a"];
    const PROMPT: &[&str] = &["stack", "deck", "folder", "kind", "type"];
    let find = |names: &[&str]| {
        row.iter()
            .position(|c| names.iter().any(|n| c.trim().eq_ignore_ascii_case(n)))
    };
    match (find(FRONT), find(BACK)) {
        (Some(f), Some(b)) => Ok(Some(Mapping {
            front: f,
            back: b,
            title: find(&["title", "name"]),
            tags: find(&["tags", "tag"]),
        })),
        _ if row
            .iter()
            .any(|c| PROMPT.iter().any(|p| c.trim().eq_ignore_ascii_case(p))) =>
        {
            Err("header must contain front and back columns".into())
        }
        _ => Ok(None),
    }
}
