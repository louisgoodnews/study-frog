#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The learner-types help topic (STORY-0261): it exists, the help screen links to it, and its copy
//! avoids the claims the evidence review does not support.

use std::fs;
use std::path::PathBuf;

use studyfrog_service::help::{PAGES, Section, supplied, title_of};

const TOPIC: &str = "learner-types";

/// Phrases the copy must never contain: a matched-style claim, or a modality claim beyond the report.
const BANNED: [&str; 12] = [
    "learning style matches",
    "matches your learning style",
    "your learning style is",
    "suits your learning style",
    "improves learning",
    "learn best",
    "visual learners",
    "auditory learners",
    "effect size",
    "dual coding",
    " d = ",
    " g = ",
];

fn docs_help(file: &str) -> PathBuf {
    PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").to_owned()),
    )
    .join("../../docs/help")
    .join(file)
}

fn copy() -> &'static str {
    supplied(TOPIC)
        .expect("the topic is in the page table")
        .text
}

/// True when the text holds a decimal number such as `0.72`, the form of the unverified effect sizes.
fn has_decimal(text: &str) -> bool {
    text.as_bytes()
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit())
}

#[test]
fn the_topic_exists_in_the_reference_section_with_a_title() {
    let page = supplied(TOPIC).expect("learner-types is a supplied page");
    assert_eq!(page.section, Section::Reference);
    assert_eq!(title_of(page.text, ""), "Learning styles and what helps");
    assert_eq!(PAGES.iter().filter(|p| p.id == TOPIC).count(), 1);
}

#[test]
fn the_help_screen_links_to_the_topic() {
    let help = fs::read_to_string(docs_help("help.md")).unwrap();
    assert!(
        help.contains("[[learner-types"),
        "help.md links to the topic"
    );
    let readme = fs::read_to_string(docs_help("README.md")).unwrap();
    assert!(readme.contains("`learner-types`"), "README lists the topic");
}

#[test]
fn the_copy_has_no_banned_phrase() {
    let text = copy().to_lowercase();
    for phrase in BANNED {
        assert!(
            !text.contains(phrase),
            "banned phrase in the copy: {phrase:?}"
        );
    }
}

#[test]
fn the_copy_quotes_only_supported_findings_without_effect_sizes() {
    let text = copy();
    assert!(text.contains("does not predict benefit"));
    assert!(text.contains("Practice testing"));
    assert!(text.contains("Narration with a diagram"));
    assert!(!has_decimal(text), "the copy holds no decimal numbers");
}
