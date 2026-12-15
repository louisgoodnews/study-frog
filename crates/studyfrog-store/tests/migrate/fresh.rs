//! Fresh and failing migrations, and refusing a newer database.

use super::helpers::TABLES;
use super::helpers::tables;
use studyfrog_store::db::open_memory;
use studyfrog_store::error::StoreError;
use studyfrog_store::migrate::{Migration, migrate, schema_version};
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn fresh_database_gets_every_table_and_is_idempotent() {
    let mut conn = open_memory().unwrap();
    assert_eq!(schema_version(&conn).unwrap(), 0);
    let latest = MIGRATIONS.len() as u32;
    assert_eq!(migrate(&mut conn, MIGRATIONS).unwrap(), latest);
    assert_eq!(migrate(&mut conn, MIGRATIONS).unwrap(), latest);
    let have = tables(&conn);
    for t in TABLES {
        assert!(have.iter().any(|h| h == t), "missing {t}");
    }
}

#[test]
fn upgrades_from_the_previous_version() {
    let next = MIGRATIONS.last().unwrap().version + 1;
    let extra = Migration {
        version: next,
        name: "extra",
        sql: "CREATE TABLE extra (x INTEGER);",
    };
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn.execute(
        "INSERT INTO review (item_uid, rating, at_ms, elapsed_days) VALUES ('A', 3, 1, 0)",
        [],
    )
    .unwrap();
    let mut all = MIGRATIONS.to_vec();
    all.push(extra);
    assert_eq!(migrate(&mut conn, &all).unwrap(), next);
    let kept: i64 = conn
        .query_row("SELECT COUNT(*) FROM review", [], |r| r.get(0))
        .unwrap();
    assert_eq!(kept, 1);
    assert!(tables(&conn).contains(&"extra".to_owned()));
}

#[test]
fn newer_database_is_refused_untouched() {
    let mut conn = open_memory().unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    let err = migrate(&mut conn, MIGRATIONS).unwrap_err();
    assert_eq!(
        err,
        StoreError::SchemaTooNew {
            found: 99,
            supported: MIGRATIONS.len() as u32,
        }
    );
    assert!(tables(&conn).is_empty());
}

#[test]
fn failed_migration_rolls_back() {
    const BAD: Migration = Migration {
        version: 1,
        name: "bad",
        sql: "CREATE TABLE ok (x); CREATE TABLE ok (x);",
    };
    let mut conn = open_memory().unwrap();
    assert!(migrate(&mut conn, &[BAD]).is_err());
    assert_eq!(schema_version(&conn).unwrap(), 0);
    assert!(tables(&conn).is_empty());
}
