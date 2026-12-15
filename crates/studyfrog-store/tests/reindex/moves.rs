//! Renames, deletes and duplicate ids.

use super::common;
use super::helpers::count;
use super::helpers::db;
use super::helpers::path_of;
use super::helpers::title_of;
use crate::common::vault::{note, write};
use std::fs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::reindex::reindex;

#[test]
fn rename_keeps_history_and_delete_does_not_erase_it() {
    let dir = crate::common::temp_dir("rename");
    let r = &dir.path;
    write(r, "old/a.md", &note(2, "A", ""));
    let mut conn = db();
    reindex(&mut conn, r).unwrap();
    let uid = format_ulid(Uid(2));
    conn.execute(
        "INSERT INTO review (item_uid, rating, at_ms, elapsed_days) VALUES (?1, 3, 1, 0)",
        [&uid],
    )
    .unwrap();

    fs::create_dir_all(r.join("new")).unwrap();
    fs::rename(r.join("old/a.md"), r.join("new/renamed.md")).unwrap();
    let report = reindex(&mut conn, r).unwrap();
    assert_eq!((report.removed, report.indexed), (1, 1));
    assert_eq!(path_of(&conn, 2).as_deref(), Some("new/renamed.md"));

    fs::remove_file(r.join("new/renamed.md")).unwrap();
    reindex(&mut conn, r).unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM item"), 0);
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM review"),
        1,
        "history survives"
    );
}

#[test]
fn duplicate_ids_fail_both_files_and_heal_when_one_goes() {
    let dir = crate::common::temp_dir("dup");
    let r = &dir.path;
    write(r, "a.md", &note(9, "A", ""));
    let mut conn = db();
    reindex(&mut conn, r).unwrap();
    assert_eq!(title_of(&conn, 9).as_deref(), Some("A"));

    write(r, "b.md", &note(9, "B", ""));
    let report = reindex(&mut conn, r).unwrap();
    assert_eq!((report.indexed, report.failed), (0, 2), "{report:?}");
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM item"), 0);
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM file WHERE error IS NOT NULL"),
        2
    );

    fs::remove_file(r.join("b.md")).unwrap();
    let healed = reindex(&mut conn, r).unwrap();
    assert_eq!((healed.indexed, healed.failed), (1, 0));
    assert_eq!(title_of(&conn, 9).as_deref(), Some("A"));
}
