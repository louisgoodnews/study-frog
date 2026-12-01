#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The `format_comparison` key of `_stack.toml` (STORY-0260): absent means off, and it round-trips.

use studyfrog_config::stack::{parse_stack_settings, render_stack_settings};
use studyfrog_core::settings::StackSettings;

#[test]
fn absent_key_is_no_choice_so_the_comparison_is_off() {
    let s = parse_stack_settings("daily_new_limit = 5\n").unwrap();
    assert_eq!(s.format_comparison, None);
}

#[test]
fn the_key_parses_and_round_trips() {
    let on = parse_stack_settings("format_comparison = true\n").unwrap();
    assert_eq!(on.format_comparison, Some(true));
    let text = render_stack_settings(&on);
    assert!(text.contains("format_comparison = true\n"), "{text}");
    assert_eq!(parse_stack_settings(&text).unwrap(), on);

    let off = StackSettings {
        format_comparison: Some(false),
        ..StackSettings::default()
    };
    assert!(render_stack_settings(&off).contains("format_comparison = false\n"));
}

#[test]
fn a_non_boolean_value_is_an_error() {
    assert!(parse_stack_settings("format_comparison = \"yes\"\n").is_err());
}
