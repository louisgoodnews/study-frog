//! The memory game's steps applied in place: starting a game, turning a card, and the clock. Each returns its effects.

use studyfrog_core::settings::{memory_best_of, with_memory_best};
use studyfrog_rehearsal::memory::{MemoryOutcome, MemorySession, flip_tile, tick_memory_timer};
use studyfrog_rehearsal::memory_summary::victory_summary;

use super::MemoryUi;
use crate::effect::{Effect, EffectBrowse, EffectVault};
use crate::modal_types::Modal;
use crate::setup::stack_source::StackSource;
use crate::state::State;

/// Starts a game from `source` with the chosen timing. Without a stack the game shows why it cannot start.
pub(super) fn start(state: &mut State, source: StackSource) -> Vec<Effect> {
    let started_ms = state.wall_ms;
    let timer = state.rehearse.memory_timer;
    let vault = state.app.vault.clone().unwrap_or_default();
    let folder = match source {
        StackSource::Stack(f) => Some(f),
        StackSource::Inbox => Some(String::new()),
        StackSource::Nothing => None,
    };
    let stack = folder.clone().unwrap_or_default();
    let prior_best_ms = memory_best_of(&state.app, &vault, &stack);
    let base = MemoryUi {
        started_ms,
        timer,
        stack,
        prior_best_ms,
        ..MemoryUi::default()
    };
    let Some(folder) = folder else {
        state.rehearse.memory = Some(MemoryUi {
            error: Some(
                "Tick a stack in the What step, or open one in the library, then start the memory game."
                    .to_owned(),
            ),
            ..base
        });
        return Vec::new();
    };
    state.rehearse.memory = Some(MemoryUi {
        loading: true,
        ..base
    });
    let stack_arg = if folder.is_empty() {
        None
    } else {
        Some(folder)
    };
    vec![Effect::Browse(EffectBrowse::MemoryDeck(stack_arg))]
}

/// Turns the card at `idx` of the open game, if it can be turned.
pub(super) fn flip(state: &mut State, idx: usize) -> Vec<Effect> {
    let Some(memory) = state.rehearse.memory.clone() else {
        return Vec::new();
    };
    let Some(session) = &memory.session else {
        return Vec::new();
    };
    match flip_tile(session, idx) {
        Ok(next) => put(state, memory, next),
        Err(_) => Vec::new(),
    }
}

/// Moves the open game's clock to the current wall time.
pub(super) fn clock(state: &mut State) -> Vec<Effect> {
    let Some(memory) = state.rehearse.memory.clone() else {
        return Vec::new();
    };
    let Some(session) = &memory.session else {
        return Vec::new();
    };
    let now = (state.wall_ms - memory.started_ms).max(0) as u64;
    let next = tick_memory_timer(session, now);
    put(state, memory, next)
}

/// Store the game's new session. A completed game's time becomes the stack's best if it beats the
/// stored one, and the settings are saved.
fn put(state: &mut State, memory: MemoryUi, session: MemorySession) -> Vec<Effect> {
    let mut memory = MemoryUi {
        session: Some(session.clone()),
        ..memory
    };
    let mut effects = Vec::new();
    let mut just_completed = false;
    if let Some(MemoryOutcome::Completed { elapsed_ms }) = session.outcome
        && !memory.recorded
    {
        memory.recorded = true;
        just_completed = true;
        let vault = state.app.vault.clone().unwrap_or_default();
        state.app = with_memory_best(&state.app, &vault, &memory.stack, elapsed_ms);
        effects.push(Effect::Vault(EffectVault::SaveAppSettings(
            state.app.clone(),
        )));
    }
    // The summary opens once, when the game is completed; later frames must not reopen it.
    let modal = just_completed
        .then(|| victory_summary(&session, memory.timer, memory.prior_best_ms))
        .flatten()
        .map(|v| Modal::MemorySummary(Box::new(v), memory.prior_best_ms));
    if modal.is_some() {
        state.modal = modal;
    }
    state.rehearse.memory = Some(memory);
    effects
}
