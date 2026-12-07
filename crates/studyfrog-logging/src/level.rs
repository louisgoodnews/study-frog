//! Level names, as they are written in configuration and directives.

use tracing::level_filters::LevelFilter;

/// Parses a level name, case-insensitively: `off`, `error`, `warn`, `info`, `debug` or `trace`.
///
/// Returns `None` for any other text.
#[must_use]
pub fn parse_level(text: &str) -> Option<LevelFilter> {
    match text.to_ascii_lowercase().as_str() {
        "off" => Some(LevelFilter::OFF),
        "error" => Some(LevelFilter::ERROR),
        "warn" => Some(LevelFilter::WARN),
        "info" => Some(LevelFilter::INFO),
        "debug" => Some(LevelFilter::DEBUG),
        "trace" => Some(LevelFilter::TRACE),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
