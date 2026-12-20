//! EPIC-095 R2: the layout of blank prompt text is made valid, and the function is idempotent.

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use studyfrog_service::prompt_normalise::normalise_blank;

#[test]
fn line_endings_become_newlines_and_the_text_ends_with_one() {
    assert_eq!(normalise_blank("a\r\nb\r\n\r\n\r\n"), "a\nb\n");
    assert_eq!(normalise_blank("a\rb"), "a\nb\n");
}

#[test]
fn leading_blank_lines_go_and_a_run_of_blank_lines_becomes_one() {
    assert_eq!(normalise_blank("\n\nx\n\n\n\ny"), "x\n\ny\n");
}

#[test]
fn an_open_fence_is_closed_at_the_end() {
    assert_eq!(
        normalise_blank("Intro\n```rust\nfn main() {}"),
        "Intro\n```rust\nfn main() {}\n```\n"
    );
    assert_eq!(normalise_blank("~~~~\ncode"), "~~~~\ncode\n~~~~\n");
}

#[test]
fn blank_lines_inside_a_code_block_are_kept() {
    assert_eq!(
        normalise_blank("```\na\n\n\nb\n```"),
        "```\na\n\n\nb\n```\n"
    );
}

#[test]
fn trailing_spaces_are_kept_because_they_mean_a_line_break() {
    assert_eq!(normalise_blank("a  \nb"), "a  \nb\n");
}

#[test]
fn empty_or_blank_text_stays_empty() {
    assert_eq!(normalise_blank(""), "");
    assert_eq!(normalise_blank("\n\n   \n"), "");
}

#[test]
fn normalising_twice_changes_nothing() {
    let samples = [
        "a\r\n\r\n\r\nb",
        "Intro\n```\nopen",
        "```\n\n\nx\n```\n\n\n",
        "~~~\n",
        "  \n text  \n",
        "",
    ];
    for sample in samples {
        let once = normalise_blank(sample);
        assert_eq!(normalise_blank(&once), once, "{sample:?}");
    }
}
