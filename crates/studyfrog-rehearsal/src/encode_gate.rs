//! Initial Learning (`Encode`) -> unassisted `RetrievalGate` state machine (EPIC-080).
//!
//! Grounds first-time encoding in Pretraining/worked-cue/self-explanation scaffolds (`SG-MECH-03`)
//! followed by a micro-retrieval check to prevent the illusion of competence, while preserving
//! full learner agency (`SG-EMP-01`) via `skip_encode_phase`.

use studyfrog_core::uid::Uid;

/// Phase of an Initial Learning (`Encode`) session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodePhase {
    /// Presenting the encoding scaffold (cue / chunk / elaborative prompt).
    Scaffold,
    /// Unassisted micro-retrieval gate for the current item.
    RetrievalGate,
    /// All items completed their encode -> retrieval check.
    Passed,
    /// Learner chose to skip/override directly into Active Recall (`SG-EMP-01`).
    Skipped,
}

/// Kind of non-authoring-burden scaffold synthesized for an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaffoldKind {
    /// Worked cue extracted from the opening clause of a Card answer.
    WorkedCue,
    /// Elaborative "why/how" self-explanation prompt for a Question.
    ElaborativePrompt,
    /// Chunked heading/summary preview for a Note.
    ConceptChunk,
}

/// One item prepared for Initial Learning (`Encode`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeItem {
    /// Vault item identifier.
    pub uid: Uid,
    /// Display title.
    pub title: String,
    /// Prompt or front text.
    pub prompt: String,
    /// Full reference answer or note excerpt.
    pub answer: String,
    /// Non-blocking scaffold cue shown during `EncodePhase::Scaffold`.
    pub hint: String,
    /// Which scaffold strategy was synthesized.
    pub scaffold: ScaffoldKind,
    /// Whether the item is unseen (`New`).
    pub is_new: bool,
}

/// Pure state of an Initial Learning (`Encode`) session (`PracticeOnly`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeGateSession {
    /// Ordered items in this batch.
    pub items: Vec<EncodeItem>,
    /// Index of the active item.
    pub index: usize,
    /// Current phase.
    pub phase: EncodePhase,
    /// Whether the reference answer is revealed in the current phase.
    pub revealed: bool,
    /// Count of items recalled without assistance at the retrieval gate.
    pub recalled_count: usize,
    /// Count of items missed at the retrieval gate.
    pub missed_uids: Vec<Uid>,
}

/// Create a new Initial Learning (`Encode`) session. Empty input starts in `Passed`.
pub fn new_encode_gate(items: Vec<EncodeItem>) -> EncodeGateSession {
    let phase = if items.is_empty() {
        EncodePhase::Passed
    } else {
        EncodePhase::Scaffold
    };
    EncodeGateSession {
        items,
        index: 0,
        phase,
        revealed: false,
        recalled_count: 0,
        missed_uids: Vec::new(),
    }
}

/// Return the currently active `EncodeItem`, if the session is still running.
pub fn current_encode_item(s: &EncodeGateSession) -> Option<&EncodeItem> {
    if matches!(s.phase, EncodePhase::Passed | EncodePhase::Skipped) {
        return None;
    }
    s.items.get(s.index)
}

/// Reveal the full answer/explanation during either `Scaffold` or `RetrievalGate`.
pub fn reveal_scaffold(s: &EncodeGateSession) -> EncodeGateSession {
    let mut next = s.clone();
    next.revealed = true;
    next
}

/// Move from `Scaffold` into the unassisted `RetrievalGate` for the current item.
pub fn proceed_to_gate(s: &EncodeGateSession) -> EncodeGateSession {
    if s.phase != EncodePhase::Scaffold {
        return s.clone();
    }
    let mut next = s.clone();
    next.phase = EncodePhase::RetrievalGate;
    next.revealed = false;
    next
}

/// Record whether the learner recalled the current item at the retrieval gate and advance.
pub fn submit_gate_result(s: &EncodeGateSession, recalled: bool) -> EncodeGateSession {
    if s.phase != EncodePhase::RetrievalGate {
        return s.clone();
    }
    let mut next = s.clone();
    if recalled {
        next.recalled_count += 1;
    } else if let Some(item) = s.items.get(s.index)
        && !next.missed_uids.contains(&item.uid)
    {
        next.missed_uids.push(item.uid);
    }
    next.index += 1;
    next.revealed = false;
    next.phase = if next.index >= next.items.len() {
        EncodePhase::Passed
    } else {
        EncodePhase::Scaffold
    };
    next
}

/// Learner agency override (`SG-EMP-01`): skip straight out of Initial Learning.
pub fn skip_encode_phase(s: &EncodeGateSession) -> EncodeGateSession {
    let mut next = s.clone();
    next.phase = EncodePhase::Skipped;
    next.revealed = false;
    next
}
