#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The plain-language progress prompt: metrics become everyday sentences, and missing data is said to be missing.

use studyfrog_report::calibration_types::CalibrationBias;
use studyfrog_report::retention::RetentionBucket;
use studyfrog_service::progress_prompt::{INSTRUCTIONS, context_of, prompt_of};
use studyfrog_service::progress_report::{
    BusyStack, Confidence, ProgressMetrics, WeakSpot, recall_of,
};

fn full() -> ProgressMetrics {
    ProgressMetrics {
        reviews_total: 240,
        reviews_today: 12,
        streak_days: 9,
        due_now: 31,
        new_items: 14,
        ready_today: 40,
        recall_percent: Some(83.4),
        expected_next_week: 55.6,
        confidence: Some(Confidence {
            bias: CalibrationBias::Overconfident,
            self_percent: Some(90.0),
            measured_percent: Some(70.0),
        }),
        stubborn_total: 4,
        stubborn: vec!["Ohm's law".into(), "Krebs cycle".into()],
        weak_spots: vec![WeakSpot {
            title: "Mitochondria".into(),
            familiar_percent: 20,
        }],
        busy_stacks: vec![BusyStack {
            title: "Biology".into(),
            due: 18,
        }],
    }
}

#[test]
fn every_measured_number_is_quoted_in_plain_sentences() {
    let text = context_of(&full());
    for quoted in [
        "240 in total, 12 today",
        "9 days in a row",
        "31 items are waiting",
        "14 have never been studied",
        "remembered it 83% of the time",
        "about 56 reviews are expected",
        "more sure of your answers than your results justify",
        "you rated yourself 90% and remembered 70%",
        "4 in total",
        "Ohm's law, Krebs cycle",
        "Mitochondria (20% known)",
        "Biology (18 due)",
    ] {
        assert!(text.contains(quoted), "missing {quoted:?} in:\n{text}");
    }
}

#[test]
fn the_context_leaves_out_technical_jargon() {
    let text = context_of(&full()).to_lowercase();
    for jargon in [
        "fsrs",
        "stability",
        "difficulty",
        "leechness",
        "sm-2",
        "params",
    ] {
        assert!(!text.contains(jargon), "jargon {jargon:?} in context");
    }
}

#[test]
fn missing_data_is_said_to_be_missing_not_invented() {
    let empty = ProgressMetrics::default();
    let text = context_of(&empty);
    assert!(text.contains("Remembering: not measured yet"), "{text}");
    assert!(
        !text.contains("Confidence:"),
        "no calibration line without data"
    );
    assert!(
        !text.contains("Stubborn items"),
        "no stubborn line without items"
    );
    assert!(!text.contains("Items you know least"));
}

#[test]
fn the_prompt_carries_the_rules_and_the_data() {
    let p = prompt_of(&full());
    assert!(p.starts_with(INSTRUCTIONS));
    assert!(p.contains("## Study data"));
    assert!(p.contains("Due now: 31 items"));
    assert!(
        p.contains("Do not invent"),
        "the rule against invented numbers is in the prompt"
    );
}

#[test]
fn recall_is_the_share_over_all_buckets_or_none() {
    let bucket = |reviews, recalled| RetentionBucket {
        from_days: 1,
        to_days: 1,
        reviews,
        recalled,
    };
    let buckets = [bucket(10, 8), bucket(0, 0), bucket(10, 6)];
    assert_eq!(recall_of(&buckets), Some(70.0));
    assert_eq!(recall_of(&[bucket(0, 0)]), None);
}
