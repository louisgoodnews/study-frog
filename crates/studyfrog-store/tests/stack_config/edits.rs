//! Editing, breaking and deleting a settings file.

use super::helpers::bump;
use super::helpers::db;
use super::helpers::setting;
use crate::common::vault::{stack, write};
use std::fs;
use studyfrog_store::reindex::reindex;
use studyfrog_store::scan::scan_vault;

#[test]
fn editing_breaking_and_deleting_a_settings_file_is_tracked() {
    let dir = crate::common::temp_dir("cfg-edit");
    let r = &dir.path;
    write(r, "deck/_stack.md", &stack(1, "Deck"));
    write(r, "deck/_stack.toml", "daily_new_limit = 5\n");
    let mut conn = db();
    reindex(&mut conn, r).unwrap();

    write(r, "deck/_stack.toml", "daily_new_limit = 7\n");
    bump(&r.join("deck/_stack.toml"));
    assert_eq!(reindex(&mut conn, r).unwrap().configs_updated, 1);
    assert_eq!(setting(&conn, "deck").unwrap().3, Some(7));

    write(
        r,
        "deck/_stack.toml",
        "daily_new_limit = 7\ncolour = \"red\"\n",
    );
    bump(&r.join("deck/_stack.toml"));
    let report = reindex(&mut conn, r).unwrap();
    assert_eq!((report.configs_updated, report.configs_invalid), (1, 1));
    assert_eq!(
        setting(&conn, "deck").unwrap().3,
        None,
        "an invalid file falls back to the defaults"
    );
    let error: String = conn
        .query_row(
            "SELECT error FROM stack_config WHERE folder = 'deck'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(error.contains("colour"), "{error}");
    let scan = scan_vault(r).unwrap();
    assert_eq!(scan.config_errors.len(), 1);
    assert!(
        scan.config_errors[0].0.ends_with("_stack.toml")
            && scan.config_errors[0].1.contains("line 2")
    );

    fs::remove_file(r.join("deck/_stack.toml")).unwrap();
    reindex(&mut conn, r).unwrap();
    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM stack_config", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 0);
    assert!(
        setting(&conn, "deck").is_some(),
        "the stack itself is still there"
    );
}
