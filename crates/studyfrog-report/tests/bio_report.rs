#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Bio summary, cooldown, and review correlation tests (`EPIC-078`, `STORY-0253`).

use studyfrog_core::bio::{BioEvent, BioKind};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::bio::{
    BioReviewPoint, correlate_bio_with_reviews, should_prompt_kind, summarize_bio,
};

#[test]
fn bio_summary_cooldown_and_correlation_compute_accurately() {
    let now = 100 * 3_600_000;
    let events = vec![
        BioEvent {
            uid: Uid(1),
            kind: BioKind::Drink,
            at_ms: UnixMs(now - 3_600_000),
            end_ms: None,
            label: Some("Water".into()),
            amount: Some("500 ml".into()),
            note: None,
        },
        BioEvent {
            uid: Uid(2),
            kind: BioKind::Eat,
            at_ms: UnixMs(now - 2 * 3_600_000),
            end_ms: None,
            label: Some("Lunch".into()),
            amount: None,
            note: None,
        },
        BioEvent {
            uid: Uid(3),
            kind: BioKind::Sleep,
            at_ms: UnixMs(now - 10 * 3_600_000),
            end_ms: Some(UnixMs(now - 3 * 3_600_000)),
            label: None,
            amount: None,
            note: None,
        },
    ];
    let s = summarize_bio(&events, now);
    assert_eq!(s.eat_count_24h, 1);
    assert_eq!(s.drink_count_24h, 1);
    assert_eq!(s.sleep_minutes_24h, 420);
    assert_eq!(s.last_sleep_minutes, Some(420));

    assert!(!should_prompt_kind(
        &events,
        BioKind::Drink,
        now,
        2 * 3_600_000
    ));
    assert!(should_prompt_kind(&events, BioKind::Drink, now, 1_800_000));

    let reviews = vec![
        BioReviewPoint {
            at_ms: now,
            recalled: true,
            latency_ms: 1200,
        },
        BioReviewPoint {
            at_ms: now - 20 * 3_600_000,
            recalled: false,
            latency_ms: 2500,
        },
    ];
    let corr = correlate_bio_with_reviews(&events, &reviews);
    assert_eq!(corr.hydrated_accuracy, Some(1.0));
    assert_eq!(corr.dehydrated_accuracy, Some(0.0));
    assert_eq!(corr.fed_accuracy, Some(1.0));
    assert_eq!(corr.unfed_accuracy, Some(0.0));
}
