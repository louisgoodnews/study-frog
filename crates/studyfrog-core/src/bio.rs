//! Bio recording domain types: eating, drinking, and sleeping events (`EPIC-078`, `STORY-0253`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks).

use crate::time::UnixMs;
use crate::uid::Uid;

/// Kind of biological / self-care event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BioKind {
    /// Meal or snack.
    Eat,
    /// Water, tea, coffee, or other hydration.
    Drink,
    /// Sleep or nap window.
    Sleep,
}

/// When rehearsal should prompt for a lightweight bio check-in (`STORY-0253`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BioPromptTiming {
    /// Never prompt during or after rehearsal.
    Off,
    /// Prompt only at natural mid-run breaks (e.g. when paused).
    MidRun,
    /// Prompt only on the post-run summary screen.
    #[default]
    PostRun,
    /// Prompt both mid-run (when paused) and post-run.
    Both,
}

/// One timestamped bio event recorded locally in the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BioEvent {
    /// Unique identifier.
    pub uid: Uid,
    /// Eat, Drink, or Sleep.
    pub kind: BioKind,
    /// Event timestamp (or sleep start timestamp).
    pub at_ms: UnixMs,
    /// Optional end timestamp (e.g. wake time for `Sleep`).
    pub end_ms: Option<UnixMs>,
    /// Optional short label (e.g. `"Lunch"`, `"Water"`, `"Night sleep"`).
    pub label: Option<String>,
    /// Optional amount (e.g. `"500 ml"`, `"7.5 h"`).
    pub amount: Option<String>,
    /// Optional free-form note.
    pub note: Option<String>,
}

/// Stable storage name for [`BioKind`].
pub fn bio_kind_name(kind: BioKind) -> &'static str {
    match kind {
        BioKind::Eat => "eat",
        BioKind::Drink => "drink",
        BioKind::Sleep => "sleep",
    }
}

/// Parse [`BioKind`] from its storage name.
pub fn bio_kind_from_name(name: &str) -> Option<BioKind> {
    match name {
        "eat" => Some(BioKind::Eat),
        "drink" => Some(BioKind::Drink),
        "sleep" => Some(BioKind::Sleep),
        _ => None,
    }
}

/// Human-readable label for [`BioKind`].
pub fn bio_kind_label(kind: BioKind) -> &'static str {
    match kind {
        BioKind::Eat => "Eat",
        BioKind::Drink => "Drink",
        BioKind::Sleep => "Sleep",
    }
}

/// Stable name for [`BioPromptTiming`].
pub fn bio_timing_name(t: BioPromptTiming) -> &'static str {
    match t {
        BioPromptTiming::Off => "off",
        BioPromptTiming::MidRun => "mid-run",
        BioPromptTiming::PostRun => "post-run",
        BioPromptTiming::Both => "both",
    }
}

/// Parse [`BioPromptTiming`] from its storage name.
pub fn bio_timing_from_name(name: &str) -> Option<BioPromptTiming> {
    match name {
        "off" => Some(BioPromptTiming::Off),
        "mid-run" => Some(BioPromptTiming::MidRun),
        "post-run" => Some(BioPromptTiming::PostRun),
        "both" => Some(BioPromptTiming::Both),
        _ => None,
    }
}
