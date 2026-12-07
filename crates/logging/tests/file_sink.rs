//! End-to-end: install the subscriber, log through the scope rules, and read the file back.
//!
//! A process can install one global subscriber, so this file holds a single test.

use std::path::Path;

use studyfrog_logging::{FileConfig, Format, LogConfig, Rotation, debug, info, init};

#[test]
fn events_reach_the_file_that_the_scope_rules_allow() {
    let dir = std::env::temp_dir().join(format!("logging-e2e-{}", std::process::id()));
    let guard = init(&config_writing_to(&dir)).expect("subscriber installs once");
    log_through_rules();
    drop(guard);

    let text = read_all(&dir);
    assert!(text.contains("scope rule lets info through"));
    assert!(!text.contains("below the rule"));
    std::fs::remove_dir_all(&dir).expect("cleanup");
}

/// The config that writes JSON lines into `dir`: `warn` overall, `file_sink=info` for this file.
fn config_writing_to(dir: &Path) -> LogConfig {
    LogConfig {
        level: "warn".into(),
        directives: "file_sink=info".into(),
        format: Format::Json,
        console: false,
        file: Some(FileConfig {
            directory: dir.to_path_buf(),
            prefix: "app".into(),
            rotation: Rotation::Never,
            keep: 1,
        }),
        redact: Vec::new(),
    }
}

/// Logs one event that the rules let through and one that they drop.
fn log_through_rules() {
    info!(marker = "kept", "scope rule lets info through");
    debug!(
        marker = "dropped",
        "below the rule, so it must not be written"
    );
}

/// The text of every file in `dir`, joined in directory order.
fn read_all(dir: &Path) -> String {
    let mut text = String::new();
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("directory exists: {e}"));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|e| panic!("readable entry: {e}"))
            .path();
        let body = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("readable file: {e}"));
        text.push_str(&body);
    }
    text
}
