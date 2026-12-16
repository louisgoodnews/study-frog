//! Match Mode UI state, effects, and message handling logic (EPIC-075, Increment 1).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all domain logic in free functions.
//!
//! The state and message types are here; `update` and `round` handle the messages.

use studyfrog_rehearsal::match_debrief::{MatchAttemptLog, MatchDebrief};
use studyfrog_rehearsal::match_mode::MatchModeSession;
use studyfrog_service::match_entries::MatchPairEntry;
use studyfrog_service::match_pairs::MatchFilter;
use studyfrog_service::match_run::MatchRound;

pub(crate) mod debrief;
mod fixtures;
mod load;
mod round;
mod update;

pub use fixtures::{default_match_pairs, new_match_ui};
pub use round::handle_restart;
pub(crate) use update::empty_match_ui;
pub use update::{request_load, update};

pub use debrief::handle_select_tile;

/// Default number of pairs per Match round.
pub const DEFAULT_PAIR_COUNT: usize = 6;

/// Worker effects requested by Match Mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchEffect {
    /// Load cleaned `(prompt, answer)` pairs from the open vault for the chosen scope and filter.
    LoadPairs {
        /// Vault-relative stack folder, or `None` for the entire vault.
        stack_folder: Option<String>,
        /// Prioritization filter.
        filter: MatchFilter,
    },
    /// Load [`MatchPairEntry`] records carrying `Uid`, due status, and familiarity metadata.
    LoadEntries {
        /// Vault-relative stack folder, or `None` for the entire vault.
        stack_folder: Option<String>,
        /// Prioritization filter.
        filter: MatchFilter,
    },
    /// Store a finished round as a practice-only run of mode `match` (STORY-0259).
    RecordRound {
        /// The round: its pairs and its time.
        round: MatchRound,
        /// Wall-clock start of the round, in Unix milliseconds.
        started_ms: i64,
    },
}

/// In-memory state of the active Match Mode UI drill.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchUiState {
    /// Active rehearsal match mode session.
    pub session: MatchModeSession,
    /// Vault-relative stack path if drill is bound to a stack (`None` = entire vault).
    pub stack_path: Option<String>,
    /// Active prioritization filter.
    pub filter: MatchFilter,
    /// Configured number of pairs per round (4, 6, or 8).
    pub pair_count: usize,
    /// Full pool of cleaned `(prompt, answer)` pairs loaded from the vault for the current scope.
    pub pool: Vec<(String, String)>,
    /// Source pairs used to initialize or restart the current round.
    pub pairs_source: Vec<(String, String)>,
    /// Full pool of vault entries carrying `Uid`, due status, and familiarity.
    pub entry_pool: Vec<MatchPairEntry>,
    /// Source entries dealt into the current round.
    pub round_entries: Vec<MatchPairEntry>,
    /// Stealth attempt and confusion log for the active round.
    pub attempt_log: MatchAttemptLog,
    /// Structured mastery debrief populated when the round completes.
    pub debrief: Option<MatchDebrief>,
    /// Monotonic round counter mixed into the shuffle seed so successive rounds always differ.
    pub round_seq: u64,
    /// Whether the worker is currently loading pairs from the vault.
    pub loading: bool,
    /// Last load error, if any.
    pub error: Option<String>,
    /// Personal best score in current app session.
    pub high_score: u32,
    /// The finished round was stored as a run (so it is stored once).
    pub recorded: bool,
}

/// Messages emitted by Match Mode UI interactions.
#[derive(Debug, Clone, PartialEq)]
pub enum MatchMsg {
    /// Start a match session with the provided prompt/answer pairs.
    Start(Vec<(String, String)>),
    /// Load real pairs from the active vault for the current scope/filter.
    StartFromVault,
    /// Worker reply containing the loaded pool of vault pairs.
    PairsLoaded(Result<Vec<(String, String)>, String>),
    /// Worker reply containing the loaded pool of vault pair entries.
    EntriesLoaded(Result<Vec<MatchPairEntry>, String>),
    /// Switch scope (`None` = entire vault, `Some(folder)` = specific stack) and reload.
    SetScope(Option<String>),
    /// Switch prioritization filter and reload.
    SetFilter(MatchFilter),
    /// Switch pairs per round (4, 6, or 8) and deal a fresh round from the loaded pool.
    SetPairCount(usize),
    /// Deal a fresh randomized subset of pairs from the loaded vault pool.
    NewRound,
    /// User clicked tile at index `tile_idx`.
    SelectTile(usize),
    /// Re-shuffles and restarts the match drill with the same current-round pairs.
    Restart,
    /// Launch a practice-only active recall drill over the missed items in the completed round.
    DrillMissed,
    /// The worker stored the finished round (or could not).
    RoundRecorded(Result<(), String>),
    /// Leave match mode screen.
    Leave,
}
