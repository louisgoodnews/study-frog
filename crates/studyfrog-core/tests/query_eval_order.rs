#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Matching by date and difficulty, combining conditions, and sorting results.

mod common;

use common::found;

#[test]
fn dates_are_fixed_or_counted_from_today_and_missing_ones_match_only_not_equal() {
    assert_eq!(found("due <= 7d"), ["Bonjour"]);
    assert_eq!(found("due > today AND due <= 2m"), ["Bonjour", "Être"]);
    assert_eq!(found("due = 2026-12-24"), ["Être"]);
    assert_eq!(found("due IS EMPTY"), ["Prime numbers", "Derivatives"]);
    assert_eq!(
        found("due != 2026-11-12"),
        ["Être", "Prime numbers", "Derivatives"]
    );
    assert_eq!(
        found("updated >= -14d"),
        ["Bonjour", "Être", "Prime numbers"]
    );
    assert_eq!(found("updated IS EMPTY"), ["Derivatives"]);
    assert_eq!(
        found("created < -6m"),
        ["Bonjour", "Être", "Prime numbers", "Derivatives"]
    );
    assert_eq!(
        found("created >= -1y AND created < 1w"),
        found("created < 1w")
    );
}

#[test]
fn difficulty_is_ordered_and_a_missing_one_matches_only_not_equal() {
    assert_eq!(found("difficulty = difficult"), ["Être"]);
    assert_eq!(found("difficulty < difficult"), ["Derivatives"]);
    assert_eq!(
        found("difficulty != easy"),
        ["Bonjour", "Être", "Prime numbers"]
    );
    assert_eq!(found("difficulty IS EMPTY"), ["Bonjour", "Prime numbers"]);
    assert_eq!(
        found("familiarity IS EMPTY"),
        ["Prime numbers", "Derivatives"]
    );
}

#[test]
fn not_and_parentheses_and_or_combine() {
    assert_eq!(found("NOT type = card"), ["Prime numbers", "Derivatives"]);
    assert_eq!(
        found("NOT (type = card OR priority = highest)"),
        ["Prime numbers"]
    );
    assert_eq!(
        found("(type = note OR type = question) AND NOT tag = exam"),
        ["Prime numbers"]
    );
    assert_eq!(
        found("status = done OR status = learning AND type = note"),
        ["Prime numbers"]
    );
}

#[test]
fn results_are_sorted_by_the_keys_with_missing_values_last_and_ties_by_path() {
    assert_eq!(
        found("ORDER BY familiarity"),
        ["Bonjour", "Être", "Prime numbers", "Derivatives"]
    );
    assert_eq!(
        found("ORDER BY familiarity DESC"),
        ["Être", "Bonjour", "Prime numbers", "Derivatives"]
    );
    assert_eq!(
        found("ORDER BY due DESC, title"),
        ["Être", "Bonjour", "Derivatives", "Prime numbers"]
    );
    assert_eq!(
        found("ORDER BY priority DESC, title"),
        ["Derivatives", "Prime numbers", "Bonjour", "Être"]
    );
    assert_eq!(
        found("ORDER BY title"),
        ["Bonjour", "Derivatives", "Prime numbers", "Être"]
            .map(String::from)
            .to_vec()
    );
    assert_eq!(
        found("type = card ORDER BY reviews DESC"),
        ["Être", "Bonjour"]
    );
    assert_eq!(
        found("ORDER BY type, status DESC"),
        ["Prime numbers", "Être", "Bonjour", "Derivatives"]
    );
}
