use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use super::*;

/// Interns a localized refusal string into a bounded static cache (capped at 256 entries).
fn intern_refusal(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// Switching to open text removes the option markers, so it needs a confirmation first.
pub fn open_text_needs_confirm(body: &str) -> bool {
    parse_choice(body).is_ok()
}

/// What a refused change says, for the answer type it would break. Nothing is saved in either case.
pub fn refusal(t: AnswerType) -> &'static str {
    let key = match t {
        AnswerType::Open => "ui-editor-choice-refuse-open",
        AnswerType::Single => "ui-editor-choice-refuse-single",
        AnswerType::Multiple => "ui-editor-choice-refuse-multiple",
    };
    intern_refusal(crate::view::help::tr(key))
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
        Err(e) => {
            let error = e.to_string();
            Some(crate::view::help::tr_args(
                "ui-editor-choice-refuse-error",
                &[("error", &error)],
            ))
        }
    }
}

/// The body of an open-text question: the prompt alone, with the option lines removed.
pub fn open_text_body(body: &str) -> String {
    match parse_choice(body).ok() {
        Some(block) => block.prompt.trim_end().to_owned(),
        None => body.to_owned(),
    }
}
