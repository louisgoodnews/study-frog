//! Stack files, corrupt files and rebuilding the index.

use super::common;
use super::helpers::count;
use super::helpers::db;
use crate::common::vault::{note, stack, write};
use rusqlite::Connection;
use studyfrog_store::reindex::reindex;

#[test]
fn adding_a_stack_file_restacks_unchanged_notes() {
    let dir = crate::common::temp_dir("restack");
    let r = &dir.path;
    write(r, "f/a.md", &note(2, "A", ""));
    let mut conn = db();
    reindex(&mut conn, r).unwrap();
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM item WHERE stack_path IS NULL"),
        1
    );

    write(r, "f/_stack.md", &stack(1, "F"));
    let report = reindex(&mut conn, r).unwrap();
    assert_eq!((report.indexed, report.restacked), (1, 1));
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM item WHERE stack_path = 'f'"),
        2
    );
}

#[test]
fn corrupt_files_are_recorded_and_recover_when_fixed() {
    let dir = crate::common::temp_dir("corrupt");
    let r = &dir.path;
    write(r, "ok.md", &note(2, "Ok", ""));
    write(r, "bad.md", "---\nid: nope\nkind: note\ntitle: t\n---\n");
    let mut conn = db();
    let first = reindex(&mut conn, r).unwrap();
    assert_eq!((first.indexed, first.failed), (1, 1));
    let error: String = conn
        .query_row("SELECT error FROM file WHERE path = 'bad.md'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(error.contains("id"), "{error}");

    write(r, "bad.md", &note(3, "Fixed", ""));
    let second = reindex(&mut conn, r).unwrap();
    assert_eq!((second.indexed, second.failed), (1, 0));
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM file WHERE error IS NOT NULL"),
        0
    );
}

#[test]
fn the_index_can_be_dropped_and_rebuilt() {
    let dir = crate::common::temp_dir("rebuild");
    let r = &dir.path;
    write(r, "a.md", &note(2, "A", "[[B]]"));
    write(r, "b.md", &note(3, "B", "#tag"));
    let mut conn = db();
    reindex(&mut conn, r).unwrap();
    let snapshot = |c: &Connection| {
        let mut s = c
            .prepare("SELECT uid, path, title FROM item ORDER BY uid")
            .unwrap();
        s.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect::<Vec<_>>()
    };
    let before = snapshot(&conn);
    conn.execute("DELETE FROM file", []).unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM item"), 0);
    let rebuilt = reindex(&mut conn, r).unwrap();
    assert_eq!(rebuilt.indexed, 2);
    assert_eq!(snapshot(&conn), before);
}
