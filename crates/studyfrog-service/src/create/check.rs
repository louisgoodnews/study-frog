//! Checks on new items and the errors they give: titles that are usable, and render failures in words.

use studyfrog_md::error::RenderError;

use crate::session::ServiceError;

/// A service error for input the user must change, with the message as given.
pub(crate) fn invalid(message: &str) -> ServiceError {
    ServiceError::Invalid(message.to_owned())
}

/// A title usable in front-matter: not blank, one line, no control characters.
pub(crate) fn check_title(title: &str) -> Result<(), ServiceError> {
    if title.trim().is_empty() {
        return Err(invalid("the title must not be empty"));
    }
    if title
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err(invalid(
            "the title must be a single line without control characters",
        ));
    }
    Ok(())
}

/// A render failure as a service error: an ambiguous separator is the user's fault, the rest is I/O.
pub(crate) fn render_error(e: RenderError) -> ServiceError {
    match e {
        RenderError::AmbiguousSeparator => {
            invalid("the front must not contain a line with only ???")
        }
        other => ServiceError::Io(other.to_string()),
    }
}
