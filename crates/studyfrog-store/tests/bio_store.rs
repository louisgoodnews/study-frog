#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! SQLite V36 bio_event store round-trip tests (`EPIC-078`).

use studyfrog_core::bio::{BioEvent, BioKind};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::bio::{delete_bio_event, insert_bio_event, list_bio_events, update_bio_event};
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn bio_events_crud_round_trips_through_v36() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();

    let ev = BioEvent {
        uid: Uid(101),
        kind: BioKind::Sleep,
        at_ms: UnixMs(1_000_000),
        end_ms: Some(UnixMs(1_000_000 + 7 * 3_600_000)),
        label: Some("Night sleep".into()),
        amount: Some("7h".into()),
        note: Some("Rested".into()),
    };
    insert_bio_event(&conn, &ev).unwrap();
    let list = list_bio_events(&conn, None, 10).unwrap();
    assert_eq!(list, vec![ev.clone()]);

    let updated = BioEvent {
        label: Some("Updated sleep".into()),
        ..ev
    };
    assert!(update_bio_event(&conn, &updated).unwrap());
    assert_eq!(
        list_bio_events(&conn, None, 10).unwrap()[0]
            .label
            .as_deref(),
        Some("Updated sleep")
    );

    assert!(delete_bio_event(&conn, &format_ulid(Uid(101))).unwrap());
    assert!(list_bio_events(&conn, None, 10).unwrap().is_empty());
}
