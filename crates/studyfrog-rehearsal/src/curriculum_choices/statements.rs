//! Statements of the curriculum chunks that offline choice questions are built from.

use std::collections::HashSet;

use crate::curriculum::Chunk;
use crate::curriculum_templates::{meaning_of, term_of};

/// One candidate statement: a definition's meaning, or a sentence of the notes.
#[derive(Clone)]
pub(super) struct Statement {
    pub(super) topic: String,
    pub(super) term: Option<String>,
    pub(super) text: String,
}

/// Distinct statements of all chunks: definitions first, then sentences of a usable length.
pub(super) fn collect_statements(chunks: &[Chunk]) -> Vec<Statement> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for c in chunks {
        for d in &c.definitions {
            let m = meaning_of(d);
            let norm = m.trim().to_lowercase();
            if !norm.is_empty() && seen.insert(norm) {
                out.push(Statement {
                    topic: c.topic.clone(),
                    term: Some(term_of(d)),
                    text: m,
                });
            }
        }
        for s in c.text.split(['.', '\n']) {
            let t = s.trim();
            let len = t.chars().count();
            if (20..=160).contains(&len) && !t.contains('=') {
                let norm = t.to_lowercase();
                if seen.insert(norm) {
                    out.push(Statement {
                        topic: c.topic.clone(),
                        term: None,
                        text: t.to_owned(),
                    });
                }
            }
        }
    }
    out
}

/// A prompt cut to the length an exam question can show.
pub(super) fn clip_prompt(s: &str) -> String {
    s.chars().take(380).collect()
}
