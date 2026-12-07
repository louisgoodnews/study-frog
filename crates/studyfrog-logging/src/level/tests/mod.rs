use tracing::level_filters::LevelFilter;

use crate::parse_level;

#[test]
fn parses_every_known_level_case_insensitively() {
    assert_eq!(parse_level("off"), Some(LevelFilter::OFF));
    assert_eq!(parse_level("ERROR"), Some(LevelFilter::ERROR));
    assert_eq!(parse_level("Warn"), Some(LevelFilter::WARN));
    assert_eq!(parse_level("info"), Some(LevelFilter::INFO));
    assert_eq!(parse_level("debug"), Some(LevelFilter::DEBUG));
    assert_eq!(parse_level("trace"), Some(LevelFilter::TRACE));
}

#[test]
fn rejects_unknown_text() {
    assert_eq!(parse_level("loud"), None);
    assert_eq!(parse_level(""), None);
}
