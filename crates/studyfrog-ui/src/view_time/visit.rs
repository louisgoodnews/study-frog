use super::limits::MIN_VIEW_MS;
use super::types::{ViewRecord, ViewTracker};

use crate::effect::{Effect, EffectRehearsal};
use crate::state::{Screen, State};

use studyfrog_core::views::ViewKind;

use studyfrog_rehearsal::reading::{expected_ms, reading_params, word_count};

/// How long the item's text should take to read at the user's reading speed; `None` for an item without words.
fn reading_time(state: &State, e: &crate::editor::Editor) -> Option<u32> {
    let words: usize = e.form.fields.iter().map(|f| word_count(&f.text)).sum();
    let params = reading_params(state.app.reading_wpm, &state.app.reading);
    (words > 0).then(|| expected_ms(words, &params))
}

/// The editor, when the item page is the screen being shown.
fn on_page(state: &State) -> Option<&crate::editor::Editor> {
    state
        .editor
        .as_deref()
        .filter(|_| state.screen == Screen::Editor)
}

/// Whether views are recorded now: tracking is not switched off and a vault is open.
fn tracking(state: &State) -> bool {
    !state.app.views_untracked && state.vault.is_some()
}

/// The records for a finished visit: the view, and an edit too when the item changed. Visits under
/// [`MIN_VIEW_MS`] give none.
fn recorded(t: &ViewTracker) -> Vec<Effect> {
    let active_ms = (t.active * 1000.0) as u32;
    if active_ms < MIN_VIEW_MS {
        return Vec::new();
    }
    let mut out = vec![Effect::Rehearsal(EffectRehearsal::RecordView(ViewRecord {
        item: t.uid,
        kind: ViewKind::View,
        active_ms,
        expected_ms: t.expected_ms,
    }))];
    if t.edited {
        out.push(Effect::Rehearsal(EffectRehearsal::RecordView(ViewRecord {
            item: t.uid,
            kind: ViewKind::Edit,
            active_ms,
            expected_ms: t.expected_ms,
        })));
    }
    out
}

/// Start, end or switch the visit so it matches the item on the page. Call after every update.
pub fn sync(state: &mut State) -> Vec<Effect> {
    let shown = on_page(state).map(|e| e.uid);
    let tracked = state.view.as_ref().map(|t| t.uid);
    let enabled = tracking(state);
    if shown == tracked && (enabled || tracked.is_none()) {
        return Vec::new();
    }
    let effects = match (&state.view, enabled) {
        (Some(t), true) => recorded(t),
        _ => Vec::new(),
    };
    let now = state.now;
    state.view = match (on_page(state), enabled) {
        (Some(e), true) => Some(ViewTracker {
            uid: e.uid,
            last_tick: now,
            last_input: now,
            active: 0.0,
            opened_hash: e.hash,
            edited: false,
            expected_ms: reading_time(state, e),
        }),
        _ => None,
    };
    effects
}
