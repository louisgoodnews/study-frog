#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Leeches: items that keep lapsing, and the time they cost (STORY-0104).

use studyfrog_core::review::Rating::{self, Again, Easy, Good, Hard};
use studyfrog_report::leech::{LeechInput, LeechReason, find_leeches, leech_rules_default};

fn item(item: u64, ratings: &[Rating], total_ms: u64, stability: f32) -> LeechInput {
    LeechInput {
        item,
        group: 1,
        ratings: ratings.to_vec(),
        total_ms,
        stability: Some(stability),
    }
}

#[test]
fn each_signal_flags_an_item_and_the_strongest_leech_comes_first() {
    let items = [
        item(1, &[Good, Good, Good], 10_000, 30.0), // fine
        item(
            2,
            &[Good, Again, Good, Again, Again, Good, Again],
            12_000,
            3.0,
        ), // 4 lapses, 7 reviews, S 3
        item(3, &[Good, Good, Hard, Again, Hard], 10_000, 5.0), // a streak of 3
        item(4, &[Good, Easy], 40_000, 20.0),       // 4 x the median time
        item(
            5,
            &[Again, Again, Again, Good, Again, Good, Again, Again],
            9_000,
            2.0,
        ),
    ];
    let leeches = find_leeches(&items, &leech_rules_default());
    let ids: Vec<u64> = leeches.iter().map(|l| l.item).collect();
    assert!(!ids.contains(&1));
    let two = leeches.iter().find(|l| l.item == 2).unwrap();
    assert_eq!((two.lapses, two.streak, two.reviews), (4, 1, 7));
    assert_eq!(
        two.reasons,
        [LeechReason::RepeatedLapses, LeechReason::StagnantStability]
    );
    assert!((two.efficiency.unwrap() - 3.0 / 7.0).abs() < 1e-6);
    let three = leeches.iter().find(|l| l.item == 3).unwrap();
    assert_eq!(
        (three.streak, &three.reasons[..]),
        (3, &[LeechReason::StruggleStreak][..])
    );
    let four = leeches.iter().find(|l| l.item == 4).unwrap();
    // median of 9 000, 10 000, 10 000, 12 000, 40 000 is 10 000
    assert!((four.time_burden.unwrap() - 4.0).abs() < 1e-6);
    assert_eq!(four.reasons, [LeechReason::HighLatencyBurden]);
    assert_eq!(
        ids[0], 5,
        "five lapses (the first Again is not a lapse) and stagnant: {leeches:?}"
    );
}

#[test]
fn time_burden_is_measured_within_the_group() {
    let mut a = item(1, &[Good], 40_000, 10.0);
    a.group = 2;
    let items = [
        a,
        item(2, &[Good], 40_000, 10.0),
        item(3, &[Good], 40_000, 10.0),
    ];
    assert!(
        find_leeches(&items, &leech_rules_default()).is_empty(),
        "everyone is as slow as their stack"
    );
}
