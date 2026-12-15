//! Views add a little; short ones are ignored and one counts per hour.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn views_add_a_little_short_ones_are_ignored_and_one_counts_per_hour() {
    let view = |h: i64, ms: u32| FamEvent::View {
        at: UnixMs(h * 3_600_000),
        active_ms: ms,
        expected_ms: None,
    };
    let note = FamContext {
        is_note: true,
        ..plain()
    };
    let one = value(&[view(0, 5_000)], 0, &note);
    assert!((one - 0.02).abs() < 0.001);
    assert_eq!(
        value(&[view(0, 500)], 0, &note),
        0.0,
        "under a second is an accident"
    );
    let burst = [
        view(0, 5_000),
        view(0, 5_000),
        FamEvent::View {
            at: UnixMs(1_800_000),
            active_ms: 5_000,
            expected_ms: None,
        },
    ];
    assert!(
        (value(&burst, 0, &note) - one).abs() < 1e-4,
        "within the hour only the first counts"
    );
    let spread = [view(0, 5_000), view(1, 5_000), view(2, 5_000)];
    assert!(value(&spread, 2, &note) > one);
}
