//! End-to-end: install the subscriber, log through the scope rules, and read the file back.
//!
//! A process can install one global subscriber, so this file holds a single test.

use studyfrog_logging::{FileConfig, Format, LogConfig, Rotation, debug, info, init};

#[test]
fn events_reach_the_file_that_the_scope_rules_allow() {
    let dir = std::env::temp_dir().join(format!("logging-e2e-{}", std::process::id()));
    let config = LogConfig {
        level: "warn".into(),
        directives: "file_sink=info".into(),
        format: Format::Json,
        console: false,
        file: Some(FileConfig {
            directory: dir.clone(),
            prefix: "app".into(),
            rotation: Rotation::Never,
            keep: 1,
        }),
    };

    let guard = init(&config).expect("subscriber installs once");
    info!(marker = "kept", "scope rule lets info through");
    debug!(
        marker = "dropped",
        "below the rule, so it must not be written"
    );
    drop(guard);

    let mut text = String::new();
    for entry in std::fs::read_dir(&dir).expect("directory exists") {
        let path = entry.expect("readable entry").path();
        text.push_str(&std::fs::read_to_string(path).expect("readable file"));
    }
    assert!(text.contains("scope rule lets info through"));
    assert!(!text.contains("below the rule"));
    std::fs::remove_dir_all(&dir).expect("cleanup");
}
