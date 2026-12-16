//! The budget and the assembled prompt of an on-device SLM request.

use serde::{Deserialize, Serialize};

/// Budget constraints for assembling an on-device SLM prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptBudget {
    /// Total token ceiling.
    pub max_total_tokens: usize,
    /// System prompt token limit.
    pub max_system_tokens: usize,
    /// Conversation history token limit.
    pub max_history_tokens: usize,
    /// Context snippet token limit.
    pub max_context_tokens: usize,
}

/// Prompt assembled under budget constraints ready for SLM generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssembledPrompt {
    /// Truncated system prompt.
    pub system_prompt: String,
    /// Windowed history turns.
    pub conversation_history: Vec<(String, String)>,
    /// Selected context snippets.
    pub context_snippets: Vec<String>,
    /// Total estimated tokens.
    pub total_estimated_tokens: usize,
}

impl Default for PromptBudget {
    fn default() -> Self {
        default_prompt_budget()
    }
}

/// Returns the default 1024-token prompt budget (system: 150, history: 150, context: 768).
pub fn default_prompt_budget() -> PromptBudget {
    PromptBudget {
        max_total_tokens: 1024,
        max_system_tokens: 150,
        max_history_tokens: 150,
        max_context_tokens: 768,
    }
}
