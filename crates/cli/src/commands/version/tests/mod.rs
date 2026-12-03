use crate::commands::version::{NAME, VERSION, snapshot, version};

#[test]
fn version_names_the_crate_and_its_version() {
    let outcome = version();
    assert_eq!(outcome.text, format!("{NAME} {VERSION}"));
    assert_eq!(outcome.data["version"], VERSION);
}

#[test]
fn snapshot_carries_the_version() {
    assert_eq!(snapshot().get("version").map(String::as_str), Some(VERSION));
}
