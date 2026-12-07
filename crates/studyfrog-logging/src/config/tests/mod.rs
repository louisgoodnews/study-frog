use crate::config::{FileConfig, Format, LogConfig, Rotation, apply_env_value};

#[test]
fn default_config_logs_info_to_the_console_in_human_format() {
    let config = LogConfig::default();
    assert_eq!(config.level, "info");
    assert_eq!(config.format, Format::Human);
    assert!(config.console);
    assert!(config.file.is_none());
}

#[test]
fn env_value_replaces_directives_only_when_present() {
    let base = LogConfig::default();
    let set = apply_env_value(base.clone(), Some("debug".to_string()));
    assert_eq!(set.directives, "debug");
    assert_eq!(set.level, base.level);
    assert_eq!(apply_env_value(base.clone(), None), base);
}

#[test]
fn config_round_trips_through_json() {
    let config = LogConfig {
        file: Some(FileConfig {
            directory: "logs".into(),
            prefix: "app".into(),
            rotation: Rotation::Daily,
            keep: 7,
        }),
        format: Format::Json,
        ..LogConfig::default()
    };
    let text = serde_json::to_string(&config).expect("serialises");
    let back: LogConfig = serde_json::from_str(&text).expect("parses");
    assert_eq!(back, config);
    assert!(text.contains("\"format\":\"json\""));
    assert!(text.contains("\"rotation\":\"daily\""));
}
