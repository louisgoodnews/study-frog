#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The run log that within-session fatigue is read from (STORY-0103).

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_report::session_log::session_samples;

fn ev(run: u128, seq: u32, t_ms: u32, item: Option<u128>, kind: EventKind) -> RunEvent {
    RunEvent {
        run: Uid(run),
        seq,
        t_ms,
        item: item.map(Uid),
        kind,
    }
}

#[test]
fn the_log_gives_position_active_time_and_latency_without_pauses() {
    let events = [
        ev(1, 0, 0, None, EventKind::RunStarted),
        ev(1, 1, 0, Some(10), EventKind::ItemShown),
        ev(1, 2, 3_000, Some(10), EventKind::ItemFlipped),
        ev(1, 3, 4_000, Some(10), EventKind::ItemRated(Rating::Good)),
        ev(1, 4, 5_000, None, EventKind::RunPaused),
        ev(1, 5, 65_000, None, EventKind::RunResumed),
        ev(1, 6, 66_000, Some(11), EventKind::ItemShown),
        ev(1, 7, 67_000, None, EventKind::RunPaused),
        ev(1, 8, 77_000, None, EventKind::RunResumed),
        ev(1, 9, 80_000, Some(11), EventKind::ItemFlipped),
        ev(1, 10, 81_000, Some(11), EventKind::ItemRated(Rating::Again)),
        ev(1, 11, 82_000, Some(12), EventKind::ItemShown),
        ev(1, 12, 83_000, Some(12), EventKind::ItemSkipped),
    ];
    let s = session_samples(&events);
    assert_eq!(s.len(), 2, "the skipped item was never rated");
    assert_eq!(
        (s[0].position, s[0].active_ms, s[0].latency_ms, s[0].item_ms),
        (1, 0, Some(3_000), 4_000)
    );
    // shown at 66 s after a 60 s pause: 6 s active; the 10 s pause while it was on screen is left out
    assert_eq!(
        (s[1].position, s[1].active_ms, s[1].shown_t_ms),
        (2, 6_000, 66_000)
    );
    assert_eq!(
        (s[1].latency_ms, s[1].item_ms, s[1].rating),
        (Some(4_000), 5_000, Rating::Again)
    );
}
