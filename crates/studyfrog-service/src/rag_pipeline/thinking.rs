//! The state shown while the model analyses the vault before it answers.

use serde::{Deserialize, Serialize};

/// State indicator for the prefill / vault analysis phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThinkingState {
    /// Whether analysis is active.
    pub is_analyzing: bool,
    /// Descriptive phase message.
    pub phase_message: String,
}

/// Initializes a new `ThinkingState` with the specified phase message.
pub fn new_thinking_state(phase: &str) -> ThinkingState {
    ThinkingState {
        is_analyzing: true,
        phase_message: phase.to_string(),
    }
}

/// Marks the thinking state as finished and clears the phase message.
pub fn complete_thinking_state(state: &mut ThinkingState) {
    state.is_analyzing = false;
    state.phase_message.clear();
}
