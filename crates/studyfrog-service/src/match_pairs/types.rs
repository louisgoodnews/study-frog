//! The types of Match mode: the filter, the request, and the loaded pool of pairs.

use studyfrog_core::time::UnixMs;

/// How Match mode prioritizes cards and questions from the selected scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MatchFilter {
    /// Draw from every card and question in scope.
    #[default]
    All,
    /// Favor due and overdue items first.
    DueFirst,
    /// Favor unstudied and lowest-familiarity items first.
    LeastFamiliar,
}

/// Parameters for loading Match mode pairs from the open vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchPairRequest {
    /// Vault-relative stack folder, or `None` for the entire vault.
    pub stack_folder: Option<String>,
    /// Ordering / prioritization mode.
    pub filter: MatchFilter,
    /// Current wall-clock timestamp used to evaluate due status and familiarity.
    pub now: UnixMs,
}

/// Loaded pool of cleaned `(prompt, answer)` pairs ready for round sampling.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatchPairPool {
    /// Cleaned, deduplicated `(prompt, answer)` pairs ordered by the active filter.
    pub pairs: Vec<(String, String)>,
    /// Total card/question items scanned in the chosen scope before deduplication.
    pub total_candidates: usize,
}
