#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Sessions and the board in SQLite.

use rusqlite::Connection;
use studyfrog_calendar::session::{Ends, Repeat, Session};
use studyfrog_core::civil::{LocalTime, date_new};
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;
use studyfrog_store::sessions::{delete_session, load_sessions, save_session};

fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

fn session(id: u128, repeat: Repeat, ends: Ends) -> Session {
    Session {
        id: Uid(id),
        title: format!("Session {id} \u{1F438}"),
        stack: Some(Uid(77)),
        start: LocalTime {
            date: date_new(2026, 11, 3).unwrap(),
            minute: 8 * 60 + 15,
        },
        duration_min: 45,
        repeat,
        ends,
        cancelled: vec![
            date_new(2026, 11, 10).unwrap(),
            date_new(2026, 11, 17).unwrap(),
        ],
        notes: "bring the deck\nand coffee".into(),
        kind: Default::default(),
        reminders: Vec::new(),
    }
}

#[test]
fn every_repeat_and_end_variant_round_trips_in_start_order() {
    let mut conn = db();
    let all = [
        session(1, Repeat::Never, Ends::Forever),
        session(
            2,
            Repeat::Daily { every: 3 },
            Ends::On(date_new(2027, 1, 31).unwrap()),
        ),
        session(
            3,
            Repeat::Weekly {
                every: 2,
                days: 0b0101010,
            },
            Ends::After(12),
        ),
        session(4, Repeat::Monthly { every: 1 }, Ends::Forever),
    ];
    for s in all.iter().rev() {
        save_session(&mut conn, s).unwrap();
    }
    let mut expected = all.to_vec();
    expected.sort_by_key(|s| (s.start, s.id));
    assert_eq!(load_sessions(&conn).unwrap(), expected);
}

#[test]
fn saving_again_replaces_and_deleting_removes_everything_of_it() {
    let mut conn = db();
    let mut s = session(1, Repeat::Never, Ends::Forever);
    save_session(&mut conn, &s).unwrap();
    s.title = "Renamed".into();
    s.stack = None;
    s.cancelled.clear();
    save_session(&mut conn, &s).unwrap();
    assert_eq!(load_sessions(&conn).unwrap(), [s.clone()]);
    let cancelled: i64 = conn
        .query_row("SELECT COUNT(*) FROM session_cancelled", [], |r| r.get(0))
        .unwrap();
    assert_eq!(cancelled, 0, "replacing rewrites the cancelled dates");

    save_session(&mut conn, &session(2, Repeat::Never, Ends::Forever)).unwrap();
    assert!(delete_session(&conn, Uid(2)).unwrap() && !delete_session(&conn, Uid(2)).unwrap());
    let left: i64 = conn
        .query_row("SELECT COUNT(*) FROM session_cancelled", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        (load_sessions(&conn).unwrap().len(), left),
        (1, 0),
        "its cancelled dates went with it"
    );
}

#[test]
fn the_database_refuses_nonsense_sessions() {
    let conn = db();
    let bad = |sql: &str| conn.execute(sql, []).is_err();
    let base = "INSERT INTO session (id, title, start_date, start_minute, duration_min, repeat_kind, repeat_every, repeat_days, ends_kind)";
    assert!(!bad(&format!(
        "{base} VALUES ('A', 't', '2026-01-01', 60, 30, 'never', 1, 0, 'forever')"
    )));
    assert!(bad(&format!(
        "{base} VALUES ('B', 't', '2026-01-01', 1500, 30, 'never', 1, 0, 'forever')"
    )));
    assert!(bad(&format!(
        "{base} VALUES ('C', 't', '2026-01-01', 60, 0, 'never', 1, 0, 'forever')"
    )));
    assert!(bad(&format!(
        "{base} VALUES ('D', 't', '2026-01-01', 60, 30, 'hourly', 1, 0, 'forever')"
    )));
    assert!(bad(&format!(
        "{base} VALUES ('E', 't', '2026-01-01', 60, 30, 'weekly', 1, 200, 'forever')"
    )));
}
