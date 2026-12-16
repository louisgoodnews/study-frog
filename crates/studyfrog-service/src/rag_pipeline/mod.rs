//! Prompt budgeting and vault context assembly for on-device SLM inference (TASK-0276).

mod assemble;
mod chunk;
mod thinking;
mod tokens;
mod types;

pub use self::assemble::assemble_rag_prompt;
pub use self::chunk::chunk_markdown_note;
pub use self::thinking::{ThinkingState, complete_thinking_state, new_thinking_state};
pub use self::tokens::{estimate_token_count, truncate_to_tokens};
pub use self::types::{AssembledPrompt, PromptBudget, default_prompt_budget};
