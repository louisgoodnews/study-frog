#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! New PDFs from old ones: rearranged and merged, with pages counted first.

mod pdf_ops_common;

use pdf_ops_common::*;

use std::fs;

use studyfrog_service::pdf_ops::{pdf_page_total, save_pdf_copy};
use studyfrog_service::session::ServiceError;

#[test]
fn a_rearranged_copy_is_written_and_the_original_stays_as_it_was() {
    let (dir, s) = session("copy");
    let before = fs::read(dir.0.join("bio/three.pdf")).unwrap();
    let saved = save_pdf_copy(
        &s,
        &request("bio/new.pdf", vec![step(0, 2, 0), step(0, 0, 90)]),
    )
    .unwrap();
    assert_eq!((saved.path.as_str(), saved.pages), ("bio/new.pdf", 2));
    let out = dir.0.join("bio/new.pdf");
    assert_eq!(
        (first_word(&out, 0).as_str(), first_word(&out, 1).as_str()),
        ("Gamma", "Alpha")
    );
    assert_eq!(fs::read(dir.0.join("bio/three.pdf")).unwrap(), before);
    let e = save_pdf_copy(&s, &request("bio/new.pdf", vec![step(0, 0, 0)])).unwrap_err();
    assert!(matches!(e, ServiceError::Invalid(m) if m.contains("already exists")));
}

#[test]
fn names_outside_the_vault_or_not_pdf_or_in_missing_folders_are_refused() {
    let (_d, s) = session("names");
    for bad in [
        "../x.pdf",
        "/tmp/x.pdf",
        "bio/x.txt",
        "nowhere/x.pdf",
        "bio//x.pdf",
    ] {
        assert!(
            save_pdf_copy(&s, &request(bad, vec![step(0, 0, 0)])).is_err(),
            "{bad}"
        );
    }
    assert!(
        save_pdf_copy(&s, &request("bio/x.pdf", Vec::new())).is_err(),
        "no pages"
    );
    assert!(
        save_pdf_copy(&s, &request("bio/x.pdf", vec![step(0, 9, 0)])).is_err(),
        "no such page"
    );
}

#[test]
fn another_file_can_be_merged_and_its_pages_counted_first() {
    let (dir, s) = session("merge");
    let other = dir.0.join("other.pdf");
    fs::write(&other, pdfmake::make(&[vec![("Delta", 72.0, 700.0)]], None)).unwrap();
    let other_path = other.display().to_string();
    assert_eq!(pdf_page_total(&s, &other_path).unwrap(), 1);
    let mut req = request(
        "merged.pdf",
        vec![step(0, 0, 0), step(1, 0, 0), step(0, 1, 0)],
    );
    req.sources.push(other_path);
    save_pdf_copy(&s, &req).unwrap();
    let out = dir.0.join("merged.pdf");
    let words: Vec<String> = (0..3).map(|i| first_word(&out, i)).collect();
    assert_eq!(words, ["Alpha", "Delta", "Beta"]);
}
