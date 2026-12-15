//! Finding ids that more than one file would index.

use super::process::Processed;
use super::process::path_of;
use crate::index::FileRow;
use crate::vault::VaultFile;
use std::collections::{HashMap, HashSet};
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::doc_meta;
use studyfrog_md::ulid::{format_ulid, parse_ulid};
use studyfrog_md::validate::find_duplicate_ids;

/// Every (path, uid) that would be indexed, to find ids shared between files.
pub(super) fn live_ids(
    listed: &[VaultFile],
    rows: &HashMap<String, FileRow>,
    processed: &[Processed],
) -> Vec<(String, Uid)> {
    let reread: HashSet<&str> = processed.iter().map(path_of).collect();
    let kept = listed
        .iter()
        .filter(|f| !reread.contains(f.rel.as_str()))
        .filter_map(|f| {
            let uid = rows.get(&f.rel)?.uid.as_deref()?;
            Some((f.rel.clone(), parse_ulid(uid)?))
        });
    let touched = processed.iter().filter_map(|p| match p {
        Processed::Touched(f) => Some((
            f.rel.clone(),
            parse_ulid(rows.get(&f.rel)?.uid.as_deref()?)?,
        )),
        Processed::Parsed(s) => s
            .outcome
            .as_ref()
            .ok()
            .map(|d| (s.file.rel.clone(), doc_meta(d).uid)),
    });
    kept.chain(touched).collect()
}

/// Reason per path for every file whose uid is used more than once.
pub(super) fn clashes(ids: &[(String, Uid)]) -> HashMap<String, String> {
    let mut reasons = HashMap::new();
    for (uid, paths) in find_duplicate_ids(ids) {
        let names: Vec<&str> = paths.iter().map(|p| p.as_str()).collect();
        let reason = format!(
            "id {} is used by several files: {}",
            format_ulid(uid),
            names.join(", ")
        );
        names.iter().for_each(|n| {
            reasons.insert((*n).to_owned(), reason.clone());
        });
    }
    reasons
}
