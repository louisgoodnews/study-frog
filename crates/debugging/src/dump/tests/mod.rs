use crate::dump::truncate_chars;

#[test]
fn long_dump_text_is_cut_to_exactly_the_limit_with_an_ellipsis() {
    let long = "a".repeat(2500);
    let cut = truncate_chars(&long, 2000);
    assert_eq!(cut.chars().count(), 2000);
    assert!(cut.ends_with('\u{2026}'));
}

#[test]
fn short_text_and_characters_are_counted_not_bytes() {
    assert_eq!(truncate_chars("short", 2000), "short");
    assert_eq!(
        truncate_chars("\u{e4}\u{e4}\u{e4}\u{e4}\u{e4}", 3),
        "\u{e4}\u{e4}\u{2026}"
    );
}

#[test]
fn zero_length_gives_empty_text() {
    assert_eq!(truncate_chars("abc", 0), "");
}
