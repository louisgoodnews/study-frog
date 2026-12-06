#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A handwriting note is refused for blank text, and a failed write reports an error and writes nothing.

mod pdf_ink_note_common;

use pdf_ink_note_common::*;

use std::fs;

use studyfrog_service::pdf_ink_note::note_from_ink;
use studyfrog_service::session::ServiceError;

#[test]
fn blank_text_is_refused_and_nothing_is_written() {
    let (dir, mut s) = session("blank");
    ink_on(&s, 0);
    let before = notes_in(&dir.0);
    let err = note_from_ink(&mut s, &req(0, "  \n "), ids(3)).unwrap_err();
    assert!(matches!(err, ServiceError::Invalid(_)), "{err:?}");
    assert_eq!(notes_in(&dir.0), before);
}

#[test]
fn a_failed_write_reports_an_error_and_writes_nothing() {
    let (dir, mut s) = session("write-fail");
    ink_on(&s, 0);
    // A directory where the note's temporary file goes makes the write fail for every user, root included.
    fs::create_dir_all(dir.0.join("bio/.handwriting-from-three-pdf-page-1.md.tmp")).unwrap();
    let result = note_from_ink(&mut s, &req(0, "Eine Zeile."), ids(4));
    assert!(matches!(result, Err(ServiceError::Io(_))), "{result:?}");
    assert_eq!(notes_in(&dir.0), 0);
}
