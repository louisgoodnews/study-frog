//! The suggestion type: where a completion starts and the text that replaces the word being typed.

/// A suggestion: what to put where the word being typed starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    /// The character index in the query where the word being typed starts.
    pub from: usize,
    /// The text to put there instead of the word.
    pub text: String,
}
