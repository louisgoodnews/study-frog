#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A note made from a page's handwriting (STORY-0267, criterion 4): the saved file parses in the md crate as a
//! note, keeps its `source` key and carries the typed text in its body.

mod pdf_ink_note_common;

use pdf_ink_note_common::*;

use std::fs;

use studyfrog_md::doc::{Doc, doc_texts};
use studyfrog_md::extra::extra_value;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::pdf_ink_note::note_from_ink;

#[test]
fn a_saved_handwriting_note_parses_as_a_note_with_its_source() {
    let (dir, mut s) = session("md-parse");
    ink_on(&s, 1);
    let (_, made) = note_from_ink(&mut s, &req(1, "Die Zelle teilt sich."), ids(3)).unwrap();
    let text = fs::read_to_string(dir.0.join(&made.path)).unwrap();
    let doc = parse_doc(&text).unwrap();
    assert!(
        matches!(doc, Doc::Note(_)),
        "the saved file is a note:\n{text}"
    );
    assert_eq!(
        extra_value(&doc, "source").as_deref(),
        Some("bio/three.pdf#page=2"),
        "{text}"
    );
    assert!(
        doc_texts(&doc)
            .iter()
            .any(|t| t.contains("Die Zelle teilt sich.")),
        "the typed text is in the body:\n{text}"
    );
    assert_eq!(extra_value(&doc, "recogniser"), None);
}

#[test]
fn recogniser_front_matter_round_trips_into_doc_extra() {
    let (dir, mut s) = session("md-parse-rec");
    ink_on(&s, 1);
    let mut r = req(1, "Die Zelle teilt sich.");
    r.recogniser = Some("TrOCR German handwritten (fhswf/TrOCR_german_handwritten)");
    let (_, made) = note_from_ink(&mut s, &r, ids(4)).unwrap();
    let text = fs::read_to_string(dir.0.join(&made.path)).unwrap();
    let doc = parse_doc(&text).unwrap();
    assert_eq!(
        extra_value(&doc, "recogniser").as_deref(),
        Some("TrOCR German handwritten (fhswf/TrOCR_german_handwritten)"),
        "{text}"
    );
}
