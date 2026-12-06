#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! End to end: a crash leaves a run recovered as aborted, and the browser lists when each item is due.

mod common;

use common::{DAY, NOW, build, drive, env, script, started};
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::review::Rating::{Again, Easy, Good};
use studyfrog_core::run::RunState;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::rehearse::recover_runs;
use studyfrog_store::runs::{load_events, load_run};

#[test]
fn a_run_left_open_by_a_crash_is_recovered_as_aborted() {
    let mut env = env();
    let mut session = started(&env, build(&env, plan_spaced(), 100, NOW));
    drive(
        &mut env,
        &mut session,
        NOW,
        vec![(0, studyfrog_rehearsal::input::Action::Start)],
    );
    drop(session); // the app "crashes" while the run is Running

    assert_eq!(recover_runs(&mut env.conn).unwrap(), 1);
    assert_eq!(
        load_run(&env.conn, Uid(100)).unwrap().unwrap().state,
        RunState::Aborted
    );
    let log = load_events(&env.conn, Uid(100)).unwrap();
    assert_eq!(
        log.last().map(|e| e.seq),
        Some(2),
        "closed with run_aborted after started + shown"
    );
}

#[test]
fn the_browser_listing_shows_when_each_item_is_next_due() {
    use studyfrog_store::overview::list_items;
    let mut env = env();
    let before: Vec<_> = list_items(&env.conn, Some("deck"))
        .unwrap()
        .into_iter()
        .map(|i| i.due)
        .collect();
    assert_eq!(before, [None, None, None], "nothing has been reviewed yet");
    let mut run = started(&env, build(&env, plan_spaced(), 100, NOW));
    drive(&mut env, &mut run, NOW, script(&[Good, Easy, Again, Good]));
    let dues: Vec<_> = list_items(&env.conn, Some("deck"))
        .unwrap()
        .into_iter()
        .map(|i| i.due)
        .collect();
    assert_eq!(
        dues,
        [
            Some(UnixMs(NOW.0 + 2 * DAY)),
            Some(UnixMs(NOW.0 + 8 * DAY)),
            Some(UnixMs(NOW.0 + DAY))
        ]
    );
}
