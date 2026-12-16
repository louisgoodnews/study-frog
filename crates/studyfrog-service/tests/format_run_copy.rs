#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The delayed recall of the format comparison is reported with the first try's rules: an interval, the words
//! "for your items, so far", and no figure below the sample minimum (STORY-0260).

mod analytics_common;

use analytics_common::*;
use studyfrog_core::format_compare::ComparedFormat;
use studyfrog_core::uid::Uid;
use studyfrog_service::format_compare::{comparison_copy, delayed_copy, set_format_comparison};
use studyfrog_store::format_compare::{OutcomeKind, OutcomeRow, insert_outcome_row};

#[test]
fn the_delayed_copy_gives_the_interval_and_the_words_for_your_items() {
    let (_d, mut s) = vault("run-fmt-copy", &[("chem", 1, "Chemistry")], &[]);
    set_format_comparison(&mut s, "chem", true).unwrap();
    for i in 0..20u128 {
        for (format, correct, base) in [
            (ComparedFormat::Flip, true, 1100),
            (ComparedFormat::Type, false, 2000),
        ] {
            insert_outcome_row(
                &s.conn,
                &OutcomeRow {
                    folder: "chem",
                    item: Uid(base + i),
                    format,
                    correct,
                    kind: OutcomeKind::Delayed,
                    run: None,
                    latency_ms: None,
                    due_ms: None,
                    item_format: None,
                    now_ms: 1,
                },
            )
            .unwrap();
        }
    }
    let delayed = delayed_copy(&s, "chem").unwrap();
    let line = &delayed.iter().find(|(k, _)| k == "flip-type").unwrap().1;
    assert!(line.contains("delayed recall accuracy"), "{line}");
    assert!(line.contains("95% interval"), "{line}");
    assert!(line.contains("for your items, so far"), "{line}");

    // The first-try copy does not count delayed recall.
    let first = comparison_copy(&s, "chem").unwrap();
    let first_line = &first.iter().find(|(k, _)| k == "flip-type").unwrap().1;
    assert!(first_line.contains("No benefit is shown"), "{first_line}");
}
