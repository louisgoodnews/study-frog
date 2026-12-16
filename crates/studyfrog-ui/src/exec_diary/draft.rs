//! Reading a diary draft's fields: the tags and stacks it lists, and the file it is saved to.
use std::fs;

use studyfrog_core::civil::format_date;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

use crate::diary_types::DiaryEditDraft;

/// Split a comma-separated list of tags into trimmed, non-empty tags.
pub(super) fn parse_tags(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

/// Split a comma-separated list of stacks into trimmed, non-empty names.
pub(super) fn parse_stacks(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|st| !st.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

/// Choose the vault-relative file of a diary entry: its date's file, or a numbered one when another entry holds it.
pub(super) fn determine_path(root: &std::path::Path, draft: &DiaryEditDraft, uid: Uid) -> String {
    if let Some(p) = &draft.path {
        return p.clone();
    }
    let base = format!("diary/{}.md", format_date(draft.date));
    let target = root.join(&base);
    if !target.exists() {
        return base;
    }
    if fs::read_to_string(&target).is_ok_and(|c| c.contains(&format_ulid(uid))) {
        return base;
    }
    for i in 1..100 {
        let suffixed = format!("diary/{}-{i}.md", format_date(draft.date));
        if !root.join(&suffixed).exists() {
            return suffixed;
        }
    }
    base
}
