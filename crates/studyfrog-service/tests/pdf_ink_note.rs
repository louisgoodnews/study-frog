#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

//! A note made from a page's handwriting (STORY-0267, step 1): it keeps the `source` key, is refused
//! when the page has no ink or the text is empty, and a failed write reports an error and writes nothing.

#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_service::create::IdSource;
use studyfrog_service::pdf_ink::save_ink;
use studyfrog_service::pdf_ink_note::{InkNoteRequest, note_from_ink};
use studyfrog_service::session::{ServiceError, VaultSession, open_vault};
use studyfrog_store::pdf_notes::{items_made_from, split_source};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn session(label: &str) -> (Dir, VaultSession) {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-inknote-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("bio")).unwrap();
    fs::write(
        dir.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n",
    )
    .unwrap();
    fs::write(dir.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000,
        random: [n; 10],
    }
}

/// One stroke on `page` (0-based), written in the viewer.
fn ink_on(session: &VaultSession, page: usize) {
    let stroke = Stroke {
        id: 1,
        page,
        color: "black".into(),
        width: 1.5,
        points: vec![
            InkPoint {
                x: 90.0,
                y: 170.0,
                ms: None,
            },
            InkPoint {
                x: 130.0,
                y: 120.0,
                ms: None,
            },
        ],
        pointer: None,
    };
    save_ink(session, "bio/three.pdf", &[stroke], 3).unwrap();
}

fn req(page: usize, text: &str) -> InkNoteRequest<'_> {
    InkNoteRequest {
        pdf: "bio/three.pdf",
        page,
        text,
        folder: "bio",
    }
}

/// Markdown files in the stack folder, to see whether anything was written.
fn notes_in(dir: &Path) -> usize {
    fs::read_dir(dir.join("bio"))
        .unwrap()
        .filter(|e| {
            e.as_ref().is_ok_and(|e| {
                e.path().extension().is_some_and(|x| x == "md")
                    && !e.file_name().to_string_lossy().starts_with('_')
            })
        })
        .count()
}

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
