//! Upgrades from the earlier schema versions, keeping their runs.

use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn v1_database_upgrades_in_place_keeping_runs() {
    let mut conn = open_memory().unwrap();
    assert_eq!(migrate(&mut conn, &MIGRATIONS[..1]).unwrap(), 1);
    conn.execute(
        "INSERT INTO run (uid, mode, state) VALUES ('R1', 'flip', 'finished')",
        [],
    )
    .unwrap();
    assert_eq!(
        migrate(&mut conn, MIGRATIONS).unwrap(),
        MIGRATIONS.len() as u32
    );
    let (order, effect, seed, requeue): (String, String, i64, bool) = conn
        .query_row(
            "SELECT order_name, effect, seed, requeue_again FROM run WHERE uid = 'R1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (order.as_str(), effect.as_str(), seed, requeue),
        ("due", "update_schedule", 0, true)
    );
    assert!(
        conn.execute("UPDATE run SET order_name = 'bogus'", [])
            .is_err(),
        "CHECK on the new column"
    );
}

#[test]
fn v2_database_upgrades_to_v3_keeping_runs_and_gaining_the_filter_and_view() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, &MIGRATIONS[..2]).unwrap();
    conn.execute("INSERT INTO run (uid, mode, state, order_name) VALUES ('R1', 'flip', 'finished', 'shuffled')", []).unwrap();
    conn.execute("INSERT INTO sm2_state (item_uid, ease, repetitions, interval_days, due_ms) VALUES ('A', 2.5, 1, 1, 5)", []).unwrap();
    assert_eq!(
        migrate(&mut conn, MIGRATIONS).unwrap(),
        MIGRATIONS.len() as u32
    );
    let (order, state): (String, String) = conn
        .query_row(
            "SELECT order_name, filter_state FROM run WHERE uid = 'R1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        (order.as_str(), state.as_str()),
        ("sequential", "any"),
        "the old order `shuffled` is now sequential plus the shuffle switch"
    );
    let last: i64 = conn
        .query_row(
            "SELECT last_review_ms FROM sm2_state WHERE item_uid = 'A'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(last, 0, "existing SM-2 rows get a default last review");
    let view: i64 = conn
        .query_row("SELECT COUNT(*) FROM stack_setting", [], |r| r.get(0))
        .unwrap();
    assert_eq!(view, 0);
}
