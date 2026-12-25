//! Memory game: turning the cards of a stack into a game once they are read. Pure.

use studyfrog_rehearsal::memory::new_memory_session;

use super::memory::{MAX_PAIRS, MISMATCH_MS, MemoryUi, limit_ms};
use crate::model::ui_language::{LangState, label, label_args};
use crate::state::State;

/// Stores the read cards as the open game's session, or the reason the game cannot start.
pub(super) fn loaded(state: &mut State, result: Result<Vec<(String, String)>, String>) {
    let Some(memory) = state.rehearse.memory.clone() else {
        return;
    };
    let seed = memory.started_ms.unsigned_abs();
    let memory = match result {
        Err(e) => MemoryUi {
            loading: false,
            error: Some(e),
            ..memory
        },
        Ok(cards) => {
            let usable = cards
                .iter()
                .filter(|(f, b)| !f.trim().is_empty() && !b.trim().is_empty())
                .count();
            if usable < 2 {
                MemoryUi {
                    loading: false,
                    error: Some(too_few_cards(&state.lang, &memory.stack)),
                    ..memory
                }
            } else {
                let session = new_memory_session(
                    &cards,
                    usable.min(MAX_PAIRS),
                    seed,
                    MISMATCH_MS,
                    limit_ms(memory.timer),
                );
                MemoryUi {
                    session: Some(session),
                    loading: false,
                    error: None,
                    ..memory
                }
            }
        }
    };
    state.rehearse.memory = Some(memory);
}

/// The message when a stack has fewer than two usable cards; it names the stack.
fn too_few_cards(lang: &LangState, stack: &str) -> String {
    if stack.is_empty() {
        label(lang, "games-memory-need-cards-inbox").into_owned()
    } else {
        label_args(lang, "games-memory-need-cards-stack", &[("stack", stack)])
    }
}
