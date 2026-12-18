#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The item page's format-fit lines (STORY-0329): no row is shown for an item the index does not hold.

use studyfrog_core::uid::Uid;
use studyfrog_service::format_fit_item::item_fit_lines;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn an_unknown_item_has_no_fit_lines() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    assert!(item_fit_lines(&conn, Uid(99)).unwrap().is_empty());
}
