#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Highlights follow their pages into a saved copy, and a split writes one file per range.

mod pdf_ops_common;

use pdf_ops_common::*;

use std::fs;
use std::sync::Arc;

use studyfrog_config::pdf_marks::{MarkKind, MarkRect, PdfMark};
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::edit::Properties;
use studyfrog_service::pdf_ops::{save_pdf_copy, split_pdf};

#[test]
fn highlights_follow_their_pages_and_properties_are_written() {
    let (dir, s) = session("marks");
    let mut req = request("marked.pdf", vec![step(0, 2, 0), step(0, 1, 0)]);
    req.marks = vec![PdfMark {
        id: 1,
        page: 1,
        kind: MarkKind::Highlight,
        color: "pink".into(),
        rects: vec![MarkRect {
            x: 72.0,
            y: 80.0,
            width: 50.0,
            height: 14.0,
        }],
        covered: "Beta".into(),
        note: "n".into(),
    }];
    req.props = Some(Properties {
        title: Some("Copy".into()),
        ..Properties::default()
    });
    let saved = save_pdf_copy(&s, &req).unwrap();
    assert_eq!(saved.skipped_marks, 0);
    let doc = lopdf::Document::load(dir.0.join("marked.pdf")).unwrap();
    let pages = doc.get_pages();
    let has_annots = |n: u32| {
        doc.get_dictionary(pages[&n])
            .unwrap()
            .get(b"Annots")
            .is_ok()
    };
    assert!(
        !has_annots(1) && has_annots(2),
        "the mark moved with page Beta to position 2"
    );
    let bytes = Arc::new(fs::read(dir.0.join("marked.pdf")).unwrap());
    assert_eq!(pdf_info(&bytes).unwrap().title.as_deref(), Some("Copy"));
}

#[test]
fn a_pdf_is_split_into_one_file_per_range_and_nothing_is_written_if_a_name_is_taken() {
    let (dir, s) = session("split");
    let names = split_pdf(&s, "bio/three.pdf", &[(0, 0), (1, 2)]).unwrap();
    assert_eq!(
        names,
        ["bio/three-pages-1-1.pdf", "bio/three-pages-2-3.pdf"]
    );
    let b = Arc::new(fs::read(dir.0.join(&names[1])).unwrap());
    assert_eq!(pdf_info(&b).unwrap().page_count, 2);
    assert!(
        split_pdf(&s, "bio/three.pdf", &[(0, 0), (2, 2)]).is_err(),
        "first name is taken"
    );
    assert!(!dir.0.join("bio/three-pages-3-3.pdf").exists());
}
