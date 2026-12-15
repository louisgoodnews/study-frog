//! Removing the stack file.

use super::helpers::bump;
use super::helpers::db;
use super::helpers::setting;
use crate::common::vault::{stack, write};
use std::fs;
use studyfrog_store::poll::{PollOutcome, PollState, poll_changes};
use studyfrog_store::reindex::reindex;

#[test]
fn removing_the_stack_file_removes_its_identity_and_a_poll_notices_toml_changes() {
    let dir = crate::common::temp_dir("cfg-poll");
    let r = &dir.path;
    write(r, "deck/_stack.md", &stack(1, "Deck"));
    write(r, "deck/_stack.toml", "daily_new_limit = 5\n");
    let mut conn = db();
    let later = i64::MAX / 2;
    let (state, first) = poll_changes(&mut conn, r, PollState::default(), later, 0).unwrap();
    assert!(matches!(first, PollOutcome::Reindexed(_)));
    assert_eq!(
        poll_changes(&mut conn, r, state, later, 0).unwrap().1,
        PollOutcome::Unchanged
    );

    write(r, "deck/_stack.toml", "daily_new_limit = 9\n");
    bump(&r.join("deck/_stack.toml"));
    let (_, second) = poll_changes(&mut conn, r, state, later, 0).unwrap();
    let PollOutcome::Reindexed(report) = second else {
        panic!("{second:?}")
    };
    assert_eq!(
        report.configs_updated, 1,
        "a settings-only change is detected by polling"
    );

    fs::remove_file(r.join("deck/_stack.md")).unwrap();
    reindex(&mut conn, r).unwrap();
    assert!(setting(&conn, "deck").is_none());
}
