//! Splits a Markdown note into chunks that each fit a token limit.

use super::tokens::estimate_token_count;

/// Adds words to a chunk until the next word would exceed `max_tokens`, then starts a new chunk.
fn split_line_by_words(line: &str, max_tokens: usize, chunks: &mut Vec<String>) {
    let mut word_chunk = String::new();
    for word in line.split_whitespace() {
        let cand = if word_chunk.is_empty() {
            word.to_string()
        } else {
            format!("{word_chunk} {word}")
        };
        if estimate_token_count(&cand) > max_tokens && !word_chunk.is_empty() {
            chunks.push(word_chunk);
            word_chunk = word.to_string();
        } else {
            word_chunk = cand;
        }
    }
    if !word_chunk.is_empty() {
        chunks.push(word_chunk);
    }
}

/// Splits one paragraph that is too large for a chunk, line by line, and by words for an overlong line.
fn split_large_paragraph(p: &str, max_tokens: usize, chunks: &mut Vec<String>) {
    let mut line_chunk = String::new();
    for line in p.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if estimate_token_count(line) > max_tokens {
            if !line_chunk.is_empty() {
                chunks.push(line_chunk.clone());
                line_chunk.clear();
            }
            split_line_by_words(line, max_tokens, chunks);
        } else {
            let cand = if line_chunk.is_empty() {
                line.to_string()
            } else {
                format!("{line_chunk}\n{line}")
            };
            if estimate_token_count(&cand) > max_tokens && !line_chunk.is_empty() {
                chunks.push(line_chunk);
                line_chunk = line.to_string();
            } else {
                line_chunk = cand;
            }
        }
    }
    if !line_chunk.is_empty() {
        chunks.push(line_chunk);
    }
}

/// Splits a markdown note into semantic chunks each fitting within `max_tokens_per_chunk`.
pub fn chunk_markdown_note(note_text: &str, max_tokens_per_chunk: usize) -> Vec<String> {
    let trimmed = note_text.trim();
    if trimmed.is_empty() || max_tokens_per_chunk == 0 {
        return Vec::new();
    }
    if estimate_token_count(trimmed) <= max_tokens_per_chunk {
        return vec![trimmed.to_string()];
    }

    let mut chunks = Vec::new();
    let paragraphs: Vec<&str> = trimmed
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();

    let mut current_chunk = String::new();

    for p in paragraphs {
        let p_tokens = estimate_token_count(p);
        if p_tokens > max_tokens_per_chunk {
            if !current_chunk.is_empty() {
                chunks.push(current_chunk.clone());
                current_chunk.clear();
            }
            split_large_paragraph(p, max_tokens_per_chunk, &mut chunks);
        } else {
            let cand = if current_chunk.is_empty() {
                p.to_string()
            } else {
                format!("{current_chunk}\n\n{p}")
            };
            if estimate_token_count(&cand) > max_tokens_per_chunk && !current_chunk.is_empty() {
                chunks.push(current_chunk);
                current_chunk = p.to_string();
            } else {
                current_chunk = cand;
            }
        }
    }

    if !current_chunk.is_empty() {
        chunks.push(current_chunk);
    }

    chunks
}
