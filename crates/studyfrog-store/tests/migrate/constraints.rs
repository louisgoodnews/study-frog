//! Constraints, foreign keys and the WAL journal.

use super::common;
use studyfrog_store::db::{open_db, open_memory};
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn constraints_and_foreign_keys_are_enforced() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    assert!(
        conn.execute(
            "INSERT INTO review (item_uid, rating, at_ms, elapsed_days) VALUES ('A', 9, 1, 0)",
            []
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO item (uid, path, kind, title) VALUES ('A', 'missing.md', 'note', 't')",
            []
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO file (path, size, mtime_ns, hash, uid) VALUES ('a.md', 1, 1, 1, 'A')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO item (uid, path, kind, title) VALUES ('A', 'a.md', 'note', 't')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO review (item_uid, rating, at_ms, elapsed_days) VALUES ('A', 3, 1, 0)",
        [],
    )
    .unwrap();
    conn.execute("DELETE FROM file WHERE path = 'a.md'", [])
        .unwrap();
    let items: i64 = conn
        .query_row("SELECT COUNT(*) FROM item", [], |r| r.get(0))
        .unwrap();
    let reviews: i64 = conn
        .query_row("SELECT COUNT(*) FROM review", [], |r| r.get(0))
        .unwrap();
    assert_eq!((items, reviews), (0, 1), "index cascades, history survives");
}

#[test]
fn file_database_uses_wal() {
    let dir = crate::common::temp_dir("wal");
    let conn = open_db(&dir.path.join("studyfrog.sqlite")).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
}
