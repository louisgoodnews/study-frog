#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A note made from a page's handwriting (STORY-0267, step 1): it keeps the `source` key, and a page without ink is refused.

mod pdf_ink_note_common;

use pdf_ink_note_common::*;

use std::fs;

use studyfrog_service::pdf_ink_note::note_from_ink;
use studyfrog_service::session::ServiceError;
use studyfrog_store::pdf_notes::{items_made_from, split_source};

#[test]
fn a_saved_note_keeps_the_page_source_and_the_viewer_lists_it() {
    let (dir, mut s) = session("save");
    ink_on(&s, 1);
    let (_, made) = note_from_ink(
        &mut s,
        &req(1, "Die Zelle teilt sich.\n\nCell division."),
        ids(1),
    )
    .unwrap();
    let text = fs::read_to_string(dir.0.join(&made.path)).unwrap();
    assert!(text.contains("source: \"bio/three.pdf#page=2\""), "{text}");
    assert!(text.contains("Die Zelle teilt sich."), "{text}");
    let found = items_made_from(&s.conn, "bio/three.pdf", Some(1)).unwrap();
    assert_eq!(
        (found.len(), found[0].kind.as_str(), found[0].page),
        (1, "note", Some(1))
    );
    assert_eq!(
        split_source("bio/three.pdf#page=2"),
        ("bio/three.pdf", Some(1))
    );
    assert!(
        items_made_from(&s.conn, "bio/three.pdf", Some(0))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_page_without_ink_is_refused_and_nothing_is_written() {
    let (dir, mut s) = session("empty-page");
    ink_on(&s, 0);
    let before = notes_in(&dir.0);
    let err = note_from_ink(&mut s, &req(2, "Text"), ids(2)).unwrap_err();
    assert!(
        matches!(&err, ServiceError::Invalid(m) if m.contains("no handwriting")),
        "{err:?}"
    );
    assert_eq!(notes_in(&dir.0), before);
}

#[test]
fn recogniser_name_is_written_when_present_and_omitted_when_none() {
    let (dir, mut s) = session("recogniser-meta");
    ink_on(&s, 1);
    let mut with_rec = req(1, "Mitose");
    with_rec.recogniser = Some("TrOCR German handwritten (fhswf/TrOCR_german_handwritten)");
    let (_, made_rec) = note_from_ink(&mut s, &with_rec, ids(5)).unwrap();
    let rec_text = fs::read_to_string(dir.0.join(&made_rec.path)).unwrap();
    assert!(
        rec_text.contains("recogniser: TrOCR German handwritten (fhswf/TrOCR_german_handwritten)"),
        "{rec_text}"
    );

    let (_, made_manual) = note_from_ink(&mut s, &req(1, "Manuell"), ids(6)).unwrap();
    let manual_text = fs::read_to_string(dir.0.join(&made_manual.path)).unwrap();
    assert!(!manual_text.contains("recogniser:"), "{manual_text}");
}
