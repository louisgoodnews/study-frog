//! Assembles the system prompt, the history and the context under the token budget.

use super::tokens::{estimate_token_count, truncate_to_tokens};
use super::types::{AssembledPrompt, PromptBudget};

/// Assembles system prompt, conversation history, and RAG context under budget limits.
pub fn assemble_rag_prompt(
    budget: &PromptBudget,
    system_prompt: &str,
    history: &[(String, String)],
    ranked_context: &[String],
    user_query: &str,
) -> AssembledPrompt {
    let system_str = truncate_to_tokens(system_prompt.trim(), budget.max_system_tokens);
    let system_tokens = estimate_token_count(&system_str);
    let query_tokens = estimate_token_count(user_query.trim());

    let remaining_for_rest = budget
        .max_total_tokens
        .saturating_sub(system_tokens + query_tokens);

    let history_budget = budget.max_history_tokens.min(remaining_for_rest);
    let mut conversation_history = Vec::new();
    let mut history_tokens = 0;
    for (speaker, text) in history.iter().rev() {
        let turn_tokens = estimate_token_count(speaker) + estimate_token_count(text);
        if history_tokens + turn_tokens <= history_budget {
            history_tokens += turn_tokens;
            conversation_history.push((speaker.clone(), text.clone()));
        } else {
            break;
        }
    }
    conversation_history.reverse();

    let remaining_for_context = remaining_for_rest.saturating_sub(history_tokens);
    let context_budget = budget.max_context_tokens.min(remaining_for_context);
    let mut context_snippets = Vec::new();
    let mut context_tokens = 0;

    for snippet in ranked_context {
        let s_trimmed = snippet.trim();
        if s_trimmed.is_empty() {
            continue;
        }
        let s_tokens = estimate_token_count(s_trimmed);
        if context_tokens + s_tokens <= context_budget {
            context_tokens += s_tokens;
            context_snippets.push(s_trimmed.to_string());
        } else if context_snippets.is_empty() && context_budget > 0 {
            let truncated = truncate_to_tokens(s_trimmed, context_budget);
            let t_tokens = estimate_token_count(&truncated);
            if t_tokens > 0 {
                context_tokens += t_tokens;
                context_snippets.push(truncated);
            }
            break;
        }
    }

    let total_estimated_tokens = (system_tokens + history_tokens + context_tokens + query_tokens)
        .min(budget.max_total_tokens);

    AssembledPrompt {
        system_prompt: system_str,
        conversation_history,
        context_snippets,
        total_estimated_tokens,
    }
}
