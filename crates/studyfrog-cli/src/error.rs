//! The error that commands return when they fail.

use std::fmt;

/// A command that failed, with the message to show the operator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandError {
    /// What went wrong, in words a person can act on.
    pub message: String,
}

/// Builds an error from its message.
#[must_use]
pub fn command_error(message: impl Into<String>) -> CommandError {
    CommandError {
        message: message.into(),
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CommandError {}
