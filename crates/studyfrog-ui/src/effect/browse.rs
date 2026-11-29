//! Stack browser, search and item lookup effects.

/// Stack browser, search and item lookup effects.
#[derive(Debug, Clone, PartialEq)]
pub enum EffectBrowse {
    /// List the items of a stack (or the inbox).
    LoadItems(crate::state::Selection),
    /// Count the items of a stack and its sub-stacks by status.
    LoadStatusCounts(crate::state::Selection),
    /// Read every item of the vault as a row of the library list.
    LoadLibrary,
    /// Read the cards of a stack (the inbox when `None`) for a memory game.
    MemoryDeck(Option<String>),
    /// Read the case studies of a stack (the inbox when `None`).
    LoadCases(Option<String>),
    /// Find what the item page shows besides the file: the items that link to it (by title) and its familiarity.
    LoadBacklinks(studyfrog_core::uid::Uid, String),
    /// Find items whose title contains this text (the global search).
    SearchItems(String),
    /// Load items for a Phase 2 serious-game or Initial Learning session.
    LoadPhase2(crate::setup::games::Phase2Kind, Option<String>),
    /// Check Guardrail G2 `Blitz` eligibility on the current scope.
    CheckBlitz(Option<String>),
    /// Load bio timeline, 24h summary, and recall correlations (`EPIC-078`).
    LoadBio,
    /// Record a quick bio event (`EPIC-078`, `STORY-0253`).
    LogBio {
        /// Eat, Drink, or Sleep.
        kind: studyfrog_core::bio::BioKind,
        /// Minutes ago (`0` = Just now).
        ago_minutes: u32,
        /// Optional sleep duration in minutes.
        duration_min: Option<u32>,
        /// Optional short label.
        label: Option<String>,
    },
    /// Delete a bio event by ULID string.
    DeleteBio(String),
}
