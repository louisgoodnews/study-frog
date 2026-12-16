//! Guessing the column mapping and whether the first row is a header.

use super::words::{ALSO_IN, BACK, FRONT, KIND, STACK, TAGS, TITLE, find, named};
use crate::xfer_csv_types::Mapping;

/// Whether the first row looks like a header: one of its cells is a known column word.
pub(super) fn looks_like_header(first: &[String]) -> bool {
    let groups: &[&[&str]] = &[&FRONT, &BACK, &TITLE, &TAGS, &STACK, &KIND, &ALSO_IN];
    first.iter().any(|c| groups.iter().any(|g| named(c, g)))
}

/// The mapping of the columns, named by the header when there is one, else by position. `None` when the file
/// has fewer than two columns for the front and the back.
pub(super) fn guess_map(head: &[String], header: bool) -> Option<Mapping> {
    let by = |names: &[&str]| header.then(|| find(head, names)).flatten();
    let (stack, kind, title, tags, also_in) =
        (by(&STACK), by(&KIND), by(&TITLE), by(&TAGS), by(&ALSO_IN));
    let taken: Vec<usize> = [stack, kind, title, tags, also_in]
        .into_iter()
        .flatten()
        .collect();
    let mut free = (0..head.len()).filter(|i| !taken.contains(i));
    let front = by(&FRONT).or_else(|| free.next())?;
    let back = by(&BACK).or_else(|| free.find(|i| *i != front))?;
    Some(Mapping {
        front,
        back,
        title,
        tags,
        stack,
        kind,
        also_in,
    })
}
