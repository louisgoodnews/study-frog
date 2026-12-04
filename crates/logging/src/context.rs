//! Spans that carry a request or command ID into every event logged inside them.

use tracing::Span;

/// A span for one request. Every event logged inside it carries `request_id`.
#[must_use]
pub fn request_span(request_id: &str) -> Span {
    tracing::info_span!("request", request_id = request_id)
}

/// A span for one command. Every event logged inside it carries `command_id`.
#[must_use]
pub fn command_span(command_id: &str) -> Span {
    tracing::info_span!("command", command_id = command_id)
}

#[cfg(test)]
mod tests;
