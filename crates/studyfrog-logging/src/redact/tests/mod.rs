use crate::redact::{PLACEHOLDER, Redacted};

#[test]
fn display_prints_the_placeholder_and_never_the_value() {
    let text = format!("{}", Redacted("hunter2"));
    assert_eq!(text, PLACEHOLDER);
    assert!(!text.contains("hunter2"));
}

#[test]
fn debug_prints_the_placeholder_and_never_the_value() {
    let text = format!("{:?}", Redacted(42_u32));
    assert_eq!(text, PLACEHOLDER);
}

#[test]
fn clones_compare_equal() {
    assert_eq!(Redacted(1), Redacted(1).clone());
}

mod sinks;

#[test]
fn a_listed_name_matches_regardless_of_case() {
    let names = ["token".to_string()];
    assert!(super::names::is_listed(&names, "TOKEN"));
    assert!(!super::names::is_listed(&names, "tokens"));
}
