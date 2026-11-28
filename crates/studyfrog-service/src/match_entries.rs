//! Load vault Match Mode pair entries preserving item `Uid`, due status, and familiarity.
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

use std::collections::HashSet;

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::match_debrief::is_due_or_weak;

use crate::content::load_doc;
use crate::library_rows::{LibraryItem, load_library_rows};
use crate::match_pairs::{
    DAY_MS, MatchFilter, MatchPairRequest, cmp_items, doc_pair, in_scope, next_xorshift64,
};
use crate::session::{ServiceError, VaultSession};

/// A Match Mode pair entry bound to its source vault item identity and SRS status.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchPairEntry {
    /// Vault item unique identifier.
    pub uid: Uid,
    /// Cleaned prompt/front text.
    pub prompt: String,
    /// Cleaned answer/back text.
    pub answer: String,
    /// Whether the item was due or overdue at load time.
    pub is_due: bool,
    /// Current familiarity score in `0.0..=1.0`, or `None` if unstudied.
    pub familiarity: Option<f32>,
}

/// Loaded pool of [`MatchPairEntry`] values together with due/weak coverage counts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MatchEntryPool {
    /// Cleaned, deduplicated pair entries ordered by the active filter.
    pub entries: Vec<MatchPairEntry>,
    /// Total card/question items scanned in scope before deduplication.
    pub total_candidates: usize,
    /// Number of entries in `entries` that are due or have familiarity `< 0.5` / `None`.
    pub due_or_weak_count: usize,
}

/// Loads cleaned, deduplicated [`MatchPairEntry`] records from the open vault.
pub fn load_match_entries(
    session: &VaultSession,
    req: &MatchPairRequest,
) -> Result<MatchEntryPool, ServiceError> {
    let mut items: Vec<LibraryItem> = load_library_rows(session, req.now)?
        .into_iter()
        .filter(|it| in_scope(it, req.stack_folder.as_deref()))
        .collect();
    let today = req.now.0.div_euclid(DAY_MS);
    items.sort_by(|a, b| cmp_items(a, b, req.filter, today));

    let total_candidates = items.len();
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    let mut due_or_weak_count = 0usize;

    for item in items {
        let Ok(doc) = load_doc(session, item.uid) else {
            continue;
        };
        let Some((prompt, answer)) = doc_pair(&doc) else {
            continue;
        };
        let key = (prompt.to_lowercase(), answer.to_lowercase());
        if !seen.insert(key) {
            continue;
        }
        let is_due = item.row.due_day.is_some_and(|d| d <= today);
        let familiarity = item.row.familiarity;
        if is_due_or_weak(is_due, familiarity) {
            due_or_weak_count += 1;
        }
        entries.push(MatchPairEntry {
            uid: item.uid,
            prompt,
            answer,
            is_due,
            familiarity,
        });
    }

    Ok(MatchEntryPool {
        entries,
        total_candidates,
        due_or_weak_count,
    })
}

/// Deterministically samples up to `count` [`MatchPairEntry`] items from `pool` using `seed`.
pub fn sample_match_entry_round(
    pool: &[MatchPairEntry],
    count: usize,
    seed: u64,
    filter: MatchFilter,
) -> Vec<MatchPairEntry> {
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }
    let window = match filter {
        MatchFilter::All => pool.len(),
        MatchFilter::DueFirst | MatchFilter::LeastFamiliar => {
            count.saturating_mul(2).min(pool.len())
        }
    };
    let mut indices: Vec<usize> = (0..window).collect();
    let mut rng = seed;
    for i in (1..indices.len()).rev() {
        let j = (next_xorshift64(&mut rng) as usize) % (i + 1);
        indices.swap(i, j);
    }
    indices
        .into_iter()
        .take(count.min(pool.len()))
        .map(|i| pool[i].clone())
        .collect()
}
