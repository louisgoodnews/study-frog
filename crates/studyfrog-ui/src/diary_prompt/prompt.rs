//! The post-rehearsal prompt record, how a new prompt is pre-filled, and how it becomes a diary draft.

use std::collections::BTreeMap;

use studyfrog_core::civil::Date;
use studyfrog_core::diary::RatingValue;
use studyfrog_core::uid::Uid;

use crate::diary_types::DiaryEditDraft;
use crate::run_state::RunView;
use crate::state::State;
use crate::view::date_picker::today_of;

use super::facts::{reviewed_items, run_stacks, run_study_minutes};

/// Post-rehearsal prompt state displayed on the run summary screen.
#[derive(Debug, Clone, PartialEq)]
pub struct RunDiaryPrompt {
    /// Civil date of the entry.
    pub date: Date,
    /// Pre-filled study minutes.
    pub study_minutes: u32,
    /// Associated rehearsal run ULID.
    pub run_uid: Uid,
    /// Associated stack references.
    pub stacks: Vec<String>,
    /// Items reviewed in this run.
    pub items: Vec<Uid>,
    /// Selected ratings by scale ID.
    pub ratings: BTreeMap<String, RatingValue>,
    /// One-line quick reflection or takeaway.
    pub note: String,
    /// Whether the user skipped this prompt.
    pub skipped: bool,
    /// Whether saving has been initiated.
    pub saved: bool,
}

/// Create a new prompt pre-filled from the state and the finished run.
pub fn prompt_new(state: &State, run: &RunView) -> RunDiaryPrompt {
    RunDiaryPrompt {
        date: today_of(state),
        study_minutes: run_study_minutes(run),
        run_uid: run.session.run.uid,
        stacks: run_stacks(state, run),
        items: reviewed_items(run),
        ratings: BTreeMap::new(),
        note: String::new(),
        skipped: false,
        saved: false,
    }
}

/// Convert prompt data into a draft for the diary pipeline.
pub fn prompt_draft(prompt: &RunDiaryPrompt) -> DiaryEditDraft {
    DiaryEditDraft {
        uid: None,
        path: None,
        date: prompt.date,
        title: String::new(),
        study_minutes: Some(prompt.study_minutes),
        tags: String::new(),
        ratings: prompt.ratings.clone(),
        stacks: prompt.stacks.join(", "),
        items: prompt.items.clone(),
        runs: vec![prompt.run_uid],
        exams: Vec::new(),
        content: prompt.note.clone(),
        is_dirty: true,
    }
}
