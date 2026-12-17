use super::*;

/// Switching to open text removes the option markers, so it needs a confirmation first.
pub fn open_text_needs_confirm(body: &str) -> bool {
    parse_choice(body).is_ok()
}

/// What a refused change says, for the answer type it would break. Nothing is saved in either case.
pub fn refusal(t: AnswerType) -> &'static str {
    match t {
        AnswerType::Open => "Open text has no options. Choose the answer type first.",
        AnswerType::Single => "Single choice needs exactly one correct option. Nothing was saved.",
        AnswerType::Multiple => {
            "Multiple select needs two or more correct options. Nothing was saved."
        }
    }
}

/// Why a choice question's body cannot be saved as it is, or `None` when it can. Open text is never refused here.
/// The body must parse as a choice (every option has text, a prompt comes first, one option is correct) and its
/// correct options must agree with the answer type. Refused text is never re-typed: the editor keeps it and says why.
pub fn body_refusal(t: AnswerType, body: &str) -> Option<String> {
    if t == AnswerType::Open {
        return None;
    }
    match parse_choice(body) {
        Ok(block) if agrees(t, &rows_of(&block)) => None,
        Ok(_) => Some(refusal(t).to_owned()),
        Err(ChoiceError::NoCorrect) => Some(refusal(t).to_owned()),
        Err(e) => Some(format!("{e}. Nothing was saved.")),
    }
}

/// The body of an open-text question: the prompt alone, with the option lines removed.
pub fn open_text_body(body: &str) -> String {
    match parse_choice(body).ok() {
        Some(block) => block.prompt.trim_end().to_owned(),
        None => body.to_owned(),
    }
}
