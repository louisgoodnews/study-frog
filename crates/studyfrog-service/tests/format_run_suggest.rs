#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The end-of-run format suggestion with real review history (STORY-0329 criterion 7, DEC-0079). The familiarity
//! before each first try comes from the item's reviews, so a suggestion follows the history it had.

mod analytics_common;

use analytics_common::*;
use studyfrog_core::format_compare::ComparedFormat;
use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_service::format_suggest_run::run_suggestion;
use studyfrog_service::session::VaultSession;
use studyfrog_store::format_compare::{OutcomeKind, OutcomeRow, insert_outcome_row};
use studyfrog_store::format_fit::{Conversion, insert_conversion};

/// The run under test.
const RUN: Uid = Uid(900);
/// Items 1 to 3 are converted from a card to a question in the run; items 4 to 6 stay cards.
const CARDS: [Card<'static>; 6] = [
    (1, "chem", "Item one", "Answer one"),
    (2, "chem", "Item two", "Answer two"),
    (3, "chem", "Item three", "Answer three"),
    (4, "chem", "Item four", "Answer four"),
    (5, "chem", "Item five", "Answer five"),
    (6, "chem", "Item six", "Answer six"),
];

/// Good ratings for each item, one day apart, from the start of the history (`T0`).
fn history(items: &[u128], count: i64) -> Vec<(u128, i64, Rating)> {
    let mut out = Vec::new();
    for &item in items {
        for k in 0..count {
            out.push((item, T0 + k * DAY, Rating::Good));
        }
    }
    out
}

/// Log a conversion of `item` from a card to a question, made in the run.
fn convert(s: &VaultSession, item: u128) {
    let c = Conversion {
        folder: "chem",
        item: Uid(item),
        from: FitFormat::Card,
        to: FitFormat::Question,
        run: Some(RUN),
        now_ms: T0 + 9 * DAY,
    };
    insert_conversion(&s.conn, &c).unwrap();
}

/// Log a first try of `item` in the run, shown in `format`, right or wrong.
fn first_try(s: &VaultSession, item: u128, format: FitFormat, correct: bool) {
    let row = OutcomeRow {
        folder: "chem",
        item: Uid(item),
        format: ComparedFormat::Flip,
        correct,
        kind: OutcomeKind::FirstTry,
        run: Some(RUN),
        latency_ms: None,
        due_ms: None,
        item_format: Some(format),
        now_ms: T0 + 10 * DAY + item as i64,
    };
    insert_outcome_row(&s.conn, &row).unwrap();
}

#[test]
fn a_more_accurate_converted_group_is_suggested_when_familiarity_is_level() {
    let (_d, s) = vault("run-suggest-level", &[("chem", 1, "Chemistry")], &CARDS);
    // Every item has the same two Good ratings before the run, so the familiarity gap is zero.
    rate_all(&s, &history(&[1, 2, 3, 4, 5, 6], 2));
    for item in [1, 2, 3] {
        convert(&s, item);
        first_try(&s, item, FitFormat::Question, true);
    }
    for (item, correct) in [(4, true), (5, false), (6, false)] {
        first_try(&s, item, FitFormat::Card, correct);
    }

    let got = run_suggestion(&s.conn, RUN).unwrap().unwrap();
    assert_eq!(got.from, FitFormat::Card);
    assert_eq!(got.to, FitFormat::Question);
    assert_eq!(got.suggestion.converted_n, 3);
    assert_eq!(got.suggestion.original_n, 3);
    assert!((got.suggestion.converted_accuracy - 1.0).abs() < 1e-9);
    assert!((got.suggestion.original_accuracy - 1.0 / 3.0).abs() < 1e-9);
}

#[test]
fn familiarity_that_explains_the_speed_gives_no_suggestion() {
    let (_d, s) = vault("run-suggest-explained", &[("chem", 1, "Chemistry")], &CARDS);
    // The converted items have four Good ratings each and the others one, so familiarity is well above theirs.
    rate_all(&s, &history(&[1, 2, 3], 4));
    rate_all(&s, &history(&[4, 5, 6], 1));
    for item in [1, 2, 3] {
        convert(&s, item);
        first_try(&s, item, FitFormat::Question, true);
    }
    for item in [4, 5, 6] {
        first_try(&s, item, FitFormat::Card, false);
    }

    assert_eq!(run_suggestion(&s.conn, RUN).unwrap(), None);
}
