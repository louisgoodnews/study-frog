#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Anki text helpers: HTML becomes plain text with picture links, and clozes are hidden or revealed.

use studyfrog_service::xfer_anki::{cloze, html_to_text};

#[test]
fn text_helpers_turn_html_and_clozes_into_markdown_text() {
    let media =
        std::collections::HashMap::from([("a.png".to_owned(), "images/anki/a.png".to_owned())]);
    assert_eq!(
        html_to_text("a<br>b <i>c</i>&amp;&lt;<img src=\"A.png\">", &media),
        "a\nb c&<![](images/anki/a.png)"
    );
    assert_eq!(html_to_text("<img src=\"missing.png\">x", &media), "x");
    assert_eq!(
        cloze("The {{c1::sun}} is a {{c2::star::kind}}", Some(1)),
        "The [...] is a star"
    );
    assert_eq!(
        cloze("The {{c1::sun}} is a {{c2::star::kind}}", None),
        "The sun is a star"
    );
    assert_eq!(cloze("broken {{c1::x", Some(1)), "broken {{c1::x");
}
