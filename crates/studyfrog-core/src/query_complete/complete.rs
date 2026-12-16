//! The suggestions for the end of a query text: those that begin with the word being typed.

use crate::query_lex::{Tok, lex};

use super::candidates::candidates;
use super::completion::Completion;

/// The suggestions for the end of `text`: those that begin with the word being typed (all that fit when it is empty).
pub fn complete(text: &str) -> Vec<Completion> {
    let Ok(toks) = lex(text) else {
        return Vec::new();
    };
    let chars = text.chars().count();
    let typing = toks
        .last()
        .filter(|t| matches!(t.tok, Tok::Word(_)) && t.end == chars + 1);
    let (before, prefix, from) = match typing {
        Some(t) => (
            &toks[..toks.len() - 1],
            if let Tok::Word(w) = &t.tok {
                w.clone()
            } else {
                String::new()
            },
            t.col - 1,
        ),
        None => (&toks[..], String::new(), chars),
    };
    let lower = prefix.to_lowercase();
    let mut found: Vec<Completion> = candidates(before)
        .into_iter()
        .filter(|c| c.to_lowercase().starts_with(&lower) && c.to_lowercase() != lower)
        .map(|text| Completion { from, text })
        .collect();
    found.truncate(8);
    found
}
