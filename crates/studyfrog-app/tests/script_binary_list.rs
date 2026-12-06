#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! `studyfrog script list` and `script install-client` in the real binary (STORY-0132).
#![cfg(unix)]

mod bin_common;
mod script_fixtures;

use bin_common::*;
use script_fixtures::CONFIG;

#[test]
fn script_list_names_the_jobs_and_what_is_wrong() {
    let home = dir("run-list-home");
    std::fs::create_dir_all(home.join("scripts")).unwrap();
    std::fs::write(home.join("scripts/scripts.toml"), CONFIG).unwrap();
    let o = Command::new(BIN)
        .args(["script", "list"])
        .env("STUDYFROG_HOME", &home)
        .output()
        .unwrap();
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(o.status.code(), Some(1), "{text}");
    assert!(
        text.contains("on-create: on_create.py [on item_created; read; 30 s]"),
        "{text}"
    );
    assert!(
        text.contains("nightly: nightly.sh [schedule \"0 3 * * *\"; write; 60 s]"),
        "{text}"
    );
    assert!(
        text.contains("error: job 3: script = \"../outside.py\""),
        "{text}"
    );
    let o = Command::new(BIN)
        .args(["script", "install-client"])
        .env("STUDYFROG_HOME", &home)
        .output()
        .unwrap();
    assert!(o.status.success());
    assert!(home.join("scripts/lib/studyfrog/__init__.py").is_file());
    let _ = std::fs::remove_dir_all(&home);
}
