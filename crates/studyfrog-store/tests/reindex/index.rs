//! Cold and warm indexing, and edits that reparse only what changed.

use super::common;
use super::helpers::bump_mtime;
use super::helpers::count;
use super::helpers::db;
use super::helpers::title_of;
use crate::common::vault::{card, note, stack, write};
use studyfrog_store::reindex::{ReindexReport, reindex};

#[test]
fn cold_then_warm_index() {
    let dir = crate::common::temp_dir("cold");
    let r = &dir.path;
    write(r, "s/_stack.md", &stack(1, "S"));
    write(r, "s/a.md", &note(2, "A", "links [[B]] and [[C#h|x]]\n"));
    write(r, "s/b.md", &card(3, "B", "q", "a"));
    let mut conn = db();

    let cold = reindex(&mut conn, r).unwrap();
    assert_eq!(
        (cold.files, cold.indexed, cold.unchanged, cold.failed),
        (3, 3, 0, 0)
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM item"), 3);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM link"), 2);
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM item WHERE stack_path = 's'"),
        3
    );

    let warm = reindex(&mut conn, r).unwrap();
    assert_eq!(
        warm,
        ReindexReport {
            files: 3,
            unchanged: 3,
            ..Default::default()
        }
    );
}

#[test]
fn edits_reparse_and_touches_do_not() {
    let dir = crate::common::temp_dir("edit");
    let r = &dir.path;
    write(r, "a.md", &note(2, "Before", ""));
    write(r, "b.md", &note(3, "Same", ""));
    let mut conn = db();
    reindex(&mut conn, r).unwrap();

    write(r, "a.md", &note(2, "After!", ""));
    bump_mtime(&r.join("b.md"));
    let report = reindex(&mut conn, r).unwrap();
    assert_eq!(
        (report.indexed, report.touched, report.unchanged),
        (1, 1, 0)
    );
    assert_eq!(title_of(&conn, 2).as_deref(), Some("After!"));
    assert_eq!(
        reindex(&mut conn, r).unwrap().unchanged,
        2,
        "stat data was refreshed"
    );
}
