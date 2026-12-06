//! How typed answers are compared: the engine choice and its persisted names.

/// How typed answers are compared with the reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnswerEngine {
    /// The language model when it is installed, else word matching.
    #[default]
    Auto,
    /// Word matching only; the language model is never loaded.
    Words,
}

/// Persisted name of an answer engine choice.
pub fn answer_engine_name(e: AnswerEngine) -> &'static str {
    match e {
        AnswerEngine::Auto => "auto",
        AnswerEngine::Words => "words",
    }
}

/// Parse an answer engine choice.
pub fn answer_engine_from_name(name: &str) -> Option<AnswerEngine> {
    match name {
        "auto" => Some(AnswerEngine::Auto),
        "words" => Some(AnswerEngine::Words),
        _ => None,
    }
}
