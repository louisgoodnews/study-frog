#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The format comparison of a deck (STORY-0260): off by default, seeded and logged assignment, outcomes, and no
//! benefit figure below the sample minimum.

mod analytics_common;

use analytics_common::*;
use studyfrog_core::format_compare::{COMPARED_FORMATS, ComparedFormat, MIN_ARM_SAMPLE};
use studyfrog_core::uid::Uid;
use studyfrog_service::format_compare::{
    assign_deck, comparison_copy, comparison_on, record_first_try, set_format_comparison,
};

fn items(range: std::ops::RangeInclusive<u128>) -> Vec<Uid> {
    range.map(Uid).collect()
}

fn logged_rows(s: &studyfrog_service::session::VaultSession, folder: &str) -> i64 {
    s.conn
        .query_row(
            "SELECT COUNT(*) FROM format_assignment WHERE folder = ?1",
            [folder],
            |r| r.get(0),
        )
        .unwrap()
}

#[test]
fn the_comparison_is_off_by_default_and_assigns_and_logs_nothing() {
    let (_d, s) = vault("format-off", &[("chem", 1, "Chemistry")], &[]);
    assert!(!comparison_on(&s.root, "chem"), "off when no choice is set");
    assert_eq!(
        assign_deck(&s, "chem", &items(1..=8), 5, 100).unwrap(),
        None
    );
    assert!(!record_first_try(&s, "chem", Uid(1), ComparedFormat::Flip, true, 100).unwrap());
    assert_eq!(logged_rows(&s, "chem"), 0);
}

#[test]
fn turning_it_on_assigns_a_seeded_logged_counterbalanced_set() {
    let (d, mut s) = vault("format-on", &[("chem", 1, "Chemistry")], &[]);
    std::fs::write(
        d.0.join("chem/_stack.toml"),
        "# chemistry\ndaily_new_limit = 7\n",
    )
    .unwrap();
    set_format_comparison(&mut s, "chem", true).unwrap();
    let text = std::fs::read_to_string(d.0.join("chem/_stack.toml")).unwrap();
    assert!(text.contains("format_comparison = true"), "{text}");
    assert!(
        text.contains("daily_new_limit = 7"),
        "other keys stay: {text}"
    );
    assert!(comparison_on(&s.root, "chem"));

    let rows = assign_deck(&s, "chem", &items(1..=8), 5, 100)
        .unwrap()
        .unwrap();
    assert_eq!(rows.len(), 8);
    assert!(
        rows.iter().all(|a| a.seed == 5),
        "the seed is logged on every row"
    );
    for f in COMPARED_FORMATS {
        assert_eq!(rows.iter().filter(|a| a.format == f).count(), 2, "{f:?}");
    }
    assert_eq!(logged_rows(&s, "chem"), 8);

    // A second call with another seed keeps the first assignment and logs only the new items.
    let again = assign_deck(&s, "chem", &items(1..=10), 9, 200)
        .unwrap()
        .unwrap();
    assert_eq!(again.len(), 10);
    assert_eq!(again.iter().filter(|a| a.item.0 <= 8).count(), 8);
    assert!(again.iter().filter(|a| a.item.0 <= 8).all(|a| a.seed == 5));
    assert!(again.iter().filter(|a| a.item.0 > 8).all(|a| a.seed == 9));

    set_format_comparison(&mut s, "chem", false).unwrap();
    assert!(!comparison_on(&s.root, "chem"));
    assert_eq!(
        assign_deck(&s, "chem", &items(1..=10), 9, 300).unwrap(),
        None
    );
}

#[test]
fn no_benefit_is_shown_below_the_minimum_sample_per_arm() {
    let (_d, mut s) = vault("format-sample", &[("chem", 1, "Chemistry")], &[]);
    set_format_comparison(&mut s, "chem", true).unwrap();
    for i in 0..(MIN_ARM_SAMPLE as u128) {
        record_first_try(&s, "chem", Uid(i + 1), ComparedFormat::Flip, true, 1).unwrap();
    }
    for i in 0..(MIN_ARM_SAMPLE as u128 - 1) {
        record_first_try(&s, "chem", Uid(i + 100), ComparedFormat::Type, false, 1).unwrap();
    }
    let copy = comparison_copy(&s, "chem").unwrap();
    let flip_type = copy.iter().find(|(k, _)| k == "flip-type").unwrap();
    assert!(
        flip_type.1.contains("No benefit is shown"),
        "{}",
        flip_type.1
    );
    assert!(!flip_type.1.contains("points"), "{}", flip_type.1);

    record_first_try(&s, "chem", Uid(999), ComparedFormat::Type, false, 1).unwrap();
    let copy = comparison_copy(&s, "chem").unwrap();
    let flip_type = copy.iter().find(|(k, _)| k == "flip-type").unwrap();
    assert!(flip_type.1.contains("95% interval"), "{}", flip_type.1);
    assert!(
        flip_type.1.contains("for your items, so far"),
        "{}",
        flip_type.1
    );
}
