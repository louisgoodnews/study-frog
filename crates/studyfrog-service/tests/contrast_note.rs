#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The distinction kept as a comparison note links both items and is updated, not duplicated (STORY-0111).

mod contrast_common;
mod recall_common;

use contrast_common::*;
use recall_common::*;

use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::bulk_undo;
use studyfrog_service::contrast::{ContrastTarget, save_contrast};
use studyfrog_store::overview::linking_to;

#[test]
fn a_comparison_note_links_every_item_and_is_updated_not_duplicated() {
    let dir = bonds("contrast-note");
    let mut s = open(&dir);
    let uids = [Uid(10), Uid(11)];
    let first = save_contrast(
        &mut s,
        &uids,
        "transfer versus sharing",
        ContrastTarget::Note,
        ids(1_700_000_000_000),
    )
    .unwrap();
    assert_eq!(
        first.written,
        ["bio/comparison-ionic-bond-vs-covalent-bond.md"]
    );
    let note = read(&dir, &first.written[0]);
    assert!(
        note.contains("title: 'Comparison: Ionic bond vs Covalent bond'")
            || note.contains("Comparison: Ionic bond vs Covalent bond"),
        "{note}"
    );
    assert!(note.contains("compares: "), "{note}");
    assert!(
        note.contains("## [[Ionic bond]]") && note.contains("## [[Covalent bond]]"),
        "{note}"
    );
    assert_eq!(
        linking_to(&s.conn, "Ionic bond", Uid(10)).unwrap().len(),
        1,
        "the card sees the note"
    );
    let before = files_in(&dir, "bio").len();
    let again = save_contrast(
        &mut s,
        &[Uid(11), Uid(10)],
        "who keeps the electrons",
        ContrastTarget::Note,
        ids(1_700_000_000_500),
    )
    .unwrap();
    assert_eq!(again.written, first.written, "the same note, in any order");
    assert_eq!(files_in(&dir, "bio").len(), before);
    assert!(read(&dir, &first.written[0]).contains("who keeps the electrons"));
    bulk_undo(&mut s, &first.undo).unwrap();
    assert_eq!(
        files_in(&dir, "bio").len(),
        before - 1,
        "undo removes the new note"
    );
}

#[test]
fn an_empty_distinction_is_refused() {
    let dir = bonds("contrast-empty");
    let mut s = open(&dir);
    assert!(
        save_contrast(
            &mut s,
            &[Uid(10), Uid(11)],
            "  ",
            ContrastTarget::Hints,
            ids(1)
        )
        .is_err()
    );
}
