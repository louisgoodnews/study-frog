//! Diary Markdown edge cases: comments, custom ratings, untitled entries and validation errors.

use studyfrog_core::diary::RatingValue;
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::parse::parse_doc;
use studyfrog_md::render::render_doc;

#[test]
fn diary_preserves_comments_and_custom_ratings() {
    let text = r#"---
id: 01K2V9B7M1N3P5R7T9W0XY1234
kind: diary
date: 2026-11-04
performance: 5
caffeine: 2
# An unmanaged comment
custom_note: high focus
# Trailing note for custom field
---
Worked in the quiet library room.
"#;
    let doc = parse_doc(text).expect("parse with custom fields");
    let Doc::Diary(ref diary) = doc else {
        panic!("expected Diary variant");
    };

    assert_eq!(diary.ratings.get("performance"), Some(&RatingValue::Int(5)));
    assert_eq!(diary.ratings.get("caffeine"), Some(&RatingValue::Int(2)));
    assert_eq!(
        diary.ratings.get("custom_note"),
        Some(&RatingValue::Text("high focus".into()))
    );

    let rendered = render_doc(&doc).expect("render with comments");
    assert!(rendered.contains("caffeine: 2"));
    assert!(rendered.contains("# An unmanaged comment"));
    assert!(rendered.contains("# Trailing note for custom field"));

    let reparsed = parse_doc(&rendered).expect("reparse with custom fields");
    assert_eq!(doc, reparsed);
}

#[test]
fn diary_optional_title_defaults_and_round_trips_without_title_key() {
    let text = r#"---
id: 01K2V9B7M1N3P5R7T9W0XY1234
kind: diary
date: 2026-11-04
focus: 4
---
No title provided in front-matter.
"#;
    let doc = parse_doc(text).expect("parse untitled diary");
    assert_eq!(doc_meta(&doc).title, "Diary: 2026-11-04");

    let Doc::Diary(ref diary) = doc else {
        panic!("expected diary");
    };
    assert_eq!(diary.custom_title, None);

    let rendered = render_doc(&doc).expect("render untitled diary");
    assert!(!rendered.contains("title:"));

    let reparsed = parse_doc(&rendered).expect("reparse untitled diary");
    assert_eq!(doc, reparsed);
}

#[test]
fn diary_validation_errors() {
    // Missing date
    let no_date = r#"---
id: 01K2V9B7M1N3P5R7T9W0XY1234
kind: diary
---
Body
"#;
    assert!(parse_doc(no_date).is_err());

    // Invalid rating (score 6 > 5)
    let bad_rating = r#"---
id: 01K2V9B7M1N3P5R7T9W0XY1234
kind: diary
date: 2026-11-04
performance: 6
---
Body
"#;
    assert!(parse_doc(bad_rating).is_err());

    // Invalid date (Feb 30)
    let bad_date = r#"---
id: 01K2V9B7M1N3P5R7T9W0XY1234
kind: diary
date: 2026-02-30
---
Body
"#;
    assert!(parse_doc(bad_date).is_err());
}
