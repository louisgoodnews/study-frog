//! Fixture helpers shared by the reindex tests: a database, row counts and file times.

use rusqlite::Connection;
use std::fs;
use std::time::{Duration, SystemTime};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

pub(super) fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

pub(super) fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

pub(super) fn title_of(conn: &Connection, uid: u128) -> Option<String> {
    let sql = "SELECT title FROM item WHERE uid = ?1";
    conn.query_row(sql, [format_ulid(Uid(uid))], |r| r.get(0))
        .ok()
}

pub(super) fn path_of(conn: &Connection, uid: u128) -> Option<String> {
    let sql = "SELECT path FROM item WHERE uid = ?1";
    conn.query_row(sql, [format_ulid(Uid(uid))], |r| r.get(0))
        .ok()
}

pub(super) fn bump_mtime(path: &std::path::Path) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
}
