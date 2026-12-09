//! The one-line and small-table keys of `app.toml` that are written by their own helpers: the choice grading, the
//! companion, and the speech-to-text model (STORY-0320). Each returns its text, empty when the value is the default.

use studyfrog_core::choice_grading::{ChoiceGrading, choice_grading_name};
use studyfrog_core::settings::AppSettings;

use crate::values::toml_string;

/// The `choice_grading` line, empty for the default scheme (STORY-0231).
pub(crate) fn choice_grading_line(g: ChoiceGrading) -> String {
    if g == ChoiceGrading::default() {
        String::new()
    } else {
        format!("choice_grading = \"{}\"\n", choice_grading_name(g))
    }
}

/// Render companion settings lines for `app.toml`.
pub(crate) fn companion_lines(s: &AppSettings) -> String {
    let mut out = String::new();
    if s.companion_off {
        out.push_str("companion_off = true\n");
    }
    if let Some(skin) = &s.companion_skin {
        out.push_str(&format!("companion_skin = {}\n", toml_string(skin)));
    }
    if s.touch_seen {
        out.push_str("touch_seen = true\n");
    }
    out
}

/// The `speech_model` line, absent when the user has not chosen (the recommended model is used) (STORY-0320).
pub(crate) fn speech_line(s: &AppSettings) -> String {
    s.speech_model
        .as_ref()
        .map(|name| {
            format!(
                "speech_model = {}
",
                toml_string(name)
            )
        })
        .unwrap_or_default()
}

/// The `language` line, absent when the language follows the operating system (TASK-0371).
pub(crate) fn language_line(s: &AppSettings) -> String {
    s.language
        .as_ref()
        .map(|tag| format!("language = {}\n", toml_string(tag)))
        .unwrap_or_default()
}
