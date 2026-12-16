//! Loads Match mode's pairs from the open vault: the cards and questions in scope, cleaned and deduplicated.

use std::collections::HashSet;

use studyfrog_md::doc::Doc;

use crate::content::load_doc;
use crate::library_rows::{LibraryItem, load_library_rows};
use crate::match_text::strip_markdown;
use crate::session::{ServiceError, VaultSession};

use super::scope::{cmp_items, in_scope};
use super::types::{MatchPairPool, MatchPairRequest};

/// Milliseconds in one day, used to turn Unix times into whole days.
pub(crate) const DAY_MS: i64 = 86_400_000;

/// The cleaned prompt and answer of a card or question, or none when either is empty or they are the same.
pub(crate) fn doc_pair(doc: &Doc) -> Option<(String, String)> {
    let (raw_p, raw_a) = match doc {
        Doc::Card(c) => (c.front.as_str(), c.back.as_str()),
        Doc::Question(q) => (q.prompt.as_str(), q.reference.as_str()),
        Doc::Note(_) | Doc::Stack(_) | Doc::Diary(_) => return None,
    };
    let prompt = strip_markdown(raw_p);
    let answer = strip_markdown(raw_a);
    if prompt.is_empty() || answer.is_empty() || prompt.eq_ignore_ascii_case(&answer) {
        return None;
    }
    Some((prompt, answer))
}

/// Load cleaned, deduplicated `(prompt, answer)` pairs from the open vault for Match mode.
pub fn load_match_pairs(
    session: &VaultSession,
    req: &MatchPairRequest,
) -> Result<MatchPairPool, ServiceError> {
    let mut items: Vec<LibraryItem> = load_library_rows(session, req.now)?
        .into_iter()
        .filter(|it| in_scope(it, req.stack_folder.as_deref()))
        .collect();
    let today = req.now.0.div_euclid(DAY_MS);
    items.sort_by(|a, b| cmp_items(a, b, req.filter, today));

    let total_candidates = items.len();
    let mut seen = HashSet::new();
    let mut pairs = Vec::new();
    for item in items {
        let Ok(doc) = load_doc(session, item.uid) else {
            continue;
        };
        let Some((prompt, answer)) = doc_pair(&doc) else {
            continue;
        };
        let key = (prompt.to_lowercase(), answer.to_lowercase());
        if seen.insert(key) {
            pairs.push((prompt, answer));
        }
    }
    Ok(MatchPairPool {
        pairs,
        total_candidates,
    })
}
