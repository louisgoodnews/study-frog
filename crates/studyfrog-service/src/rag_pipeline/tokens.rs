//! Token estimates and truncation for prompt text.

/// Estimates token count using standard heuristic (~4 characters per token).
pub fn estimate_token_count(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

/// Truncates `text` so its estimated token count does not exceed `max_tokens`.
pub fn truncate_to_tokens(text: &str, max_tokens: usize) -> String {
    if estimate_token_count(text) <= max_tokens {
        text.to_string()
    } else {
        text.chars().take(max_tokens * 4).collect()
    }
}
