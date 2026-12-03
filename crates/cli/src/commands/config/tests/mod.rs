use std::path::PathBuf;

use studyfrog_logging::LogConfig;

use crate::commands::config::{check_config, show, validate};
use crate::context::context_of;

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("cli-config-{}-{name}", std::process::id()))
}

#[test]
fn show_prints_the_effective_configuration() {
    let context = context_of(LogConfig::default());
    let outcome = show(&context).expect("shows");
    assert!(outcome.text.contains("\"level\": \"info\""));
    assert_eq!(outcome.data["level"], "info");
}

#[test]
fn check_config_accepts_a_valid_default_configuration() {
    assert_eq!(check_config(&LogConfig::default()), Ok(()));
}

#[test]
fn check_config_names_an_unknown_default_level() {
    let config = LogConfig {
        level: "loud".into(),
        ..LogConfig::default()
    };
    assert_eq!(
        check_config(&config),
        Err("unknown default level `loud`".to_string())
    );
}

#[test]
fn validate_accepts_a_good_file_and_rejects_a_bad_one() {
    let good = scratch("good.json");
    std::fs::write(
        &good,
        serde_json::to_string(&LogConfig::default()).expect("serialises"),
    )
    .expect("writes");
    assert!(validate(&good).is_ok());

    let bad = scratch("bad.json");
    std::fs::write(&bad, "{ not json").expect("writes");
    assert!(validate(&bad).is_err());

    let missing = scratch("missing.json");
    assert!(validate(&missing).is_err());

    std::fs::remove_file(&good).expect("cleanup");
    std::fs::remove_file(&bad).expect("cleanup");
}
