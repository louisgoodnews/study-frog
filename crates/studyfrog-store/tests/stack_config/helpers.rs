//! Fixture helpers shared by the stack settings tests.

use rusqlite::Connection;
use std::fs;
use std::time::{Duration, SystemTime};
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

pub(super) fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

type Row = (
    String,
    Option<String>,
    Option<f64>,
    Option<i64>,
    Option<i64>,
);

pub(super) fn setting(conn: &Connection, folder: &str) -> Option<Row> {
    let sql = "SELECT uid, scheduler, request_retention, daily_new_limit, daily_review_limit FROM stack_setting WHERE folder = ?1";
    conn.query_row(sql, [folder], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
    })
    .ok()
    .map(
        |(uid, sched, ret, new, _review): (String, _, _, _, Option<i64>)| {
            (uid, sched, ret, new, _review)
        },
    )
}

pub(super) fn bump(path: &std::path::Path) {
    let f = fs::File::options().write(true).open(path).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
}
