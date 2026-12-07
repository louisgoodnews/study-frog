use studyfrog_logging::{Format, LogConfig};

use crate::logging_config::{LogFlags, parse, resolve};

fn from_file() -> LogConfig {
    LogConfig {
        level: "warn".to_string(),
        directives: "my_crate=trace".to_string(),
        format: Format::Json,
        console: false,
        file: None,
        redact: Vec::new(),
    }
}

#[test]
fn nothing_given_means_the_defaults() {
    assert_eq!(
        resolve(None, None, &LogFlags::default()),
        LogConfig::default()
    );
}

#[test]
fn the_file_replaces_the_defaults() {
    let config = resolve(Some(from_file()), None, &LogFlags::default());
    assert_eq!(config, from_file());
}

#[test]
fn the_environment_replaces_only_the_directives() {
    let config = resolve(
        Some(from_file()),
        Some("studyfrog=debug".to_string()),
        &LogFlags::default(),
    );
    assert_eq!(config.directives, "studyfrog=debug");
    assert_eq!(config.level, "warn");
    assert_eq!(config.format, Format::Json);
}

#[test]
fn flags_win_over_the_environment_and_the_file() {
    let flags = LogFlags {
        log_config: None,
        log_level: Some("error".to_string()),
        log_directives: Some("crate_a=debug".to_string()),
    };
    let config = resolve(
        Some(from_file()),
        Some("studyfrog=debug".to_string()),
        &flags,
    );
    assert_eq!(config.level, "error");
    assert_eq!(config.directives, "crate_a=debug");
    assert!(!config.console);
}

#[test]
fn a_file_that_is_not_a_configuration_is_refused() {
    assert!(parse("{not json").is_err());
    assert!(parse("{\"level\": 3}").is_err());
}

#[test]
fn a_serialised_configuration_parses_back() {
    let text = serde_json::to_string(&from_file()).expect("serialises");
    assert_eq!(parse(&text), Ok(from_file()));
}
