//! Post-rehearsal diary prompt data and logic. Pure data and free functions.
//! See Section 5 of `docs/specs/diary.md`.

use studyfrog_core::diary::RatingValue;

use crate::diary_types::DiaryEffect;
use crate::effect::Effect;
use crate::state::{Screen, State};

mod facts;
mod prompt;

pub use facts::{reviewed_items, run_stacks, run_study_minutes};
pub use prompt::{RunDiaryPrompt, prompt_draft, prompt_new};

/// The active prompt of the finished run, made on first use.
fn ensure_prompt(state: &mut State) -> Option<&mut RunDiaryPrompt> {
    if let Some(run) = &state.rehearse.run
        && run.diary_prompt.is_none()
    {
        let prompt = prompt_new(state, run);
        state.rehearse.run.as_mut()?.diary_prompt = Some(prompt);
    }
    state.rehearse.run.as_mut()?.diary_prompt.as_mut()
}

/// Update a rating in the active prompt.
pub fn update_rating(state: &mut State, scale: String, val: Option<RatingValue>) -> Vec<Effect> {
    if let Some(p) = ensure_prompt(state) {
        match val {
            Some(v) => {
                p.ratings.insert(scale, v);
            }
            None => {
                p.ratings.remove(&scale);
            }
        }
    }
    Vec::new()
}

/// Update the reflection note text in the active prompt.
pub fn update_note(state: &mut State, note: String) -> Vec<Effect> {
    if let Some(p) = ensure_prompt(state) {
        p.note = note;
    }
    Vec::new()
}

/// Skip and dismiss the prompt.
pub fn update_skip(state: &mut State) -> Vec<Effect> {
    if let Some(p) = ensure_prompt(state) {
        p.skipped = true;
    }
    Vec::new()
}

/// Submit the prompt as a diary entry.
pub fn update_submit(state: &mut State) -> Vec<Effect> {
    let Some(p) = ensure_prompt(state) else {
        return Vec::new();
    };
    p.saved = true;
    let draft = prompt_draft(p);
    vec![Effect::Diary(DiaryEffect::SaveEntry(Box::new(draft)))]
}

/// Expand the prompt into the full diary editor.
pub fn update_expand(state: &mut State) -> Vec<Effect> {
    if let Some(mut run) = state.rehearse.run.take() {
        let p = run
            .diary_prompt
            .take()
            .unwrap_or_else(|| prompt_new(state, &run));
        let draft = prompt_draft(&p);
        state.diary.active_entry = Some(draft);
        state.screen = Screen::Diary;
    }
    Vec::new()
}
