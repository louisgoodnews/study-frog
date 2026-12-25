#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault and page ink for the handwriting-note tests.

#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_service::create::IdSource;
use studyfrog_service::pdf_ink::save_ink;
use studyfrog_service::pdf_ink_note::InkNoteRequest;
use studyfrog_service::session::{VaultSession, open_vault};

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn session(label: &str) -> (Dir, VaultSession) {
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

pub fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000,
        random: [n; 10],
    }
}

/// One stroke on `page` (0-based), written in the viewer.
pub fn ink_on(session: &VaultSession, page: usize) {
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

pub fn req(page: usize, text: &str) -> InkNoteRequest<'_> {
    InkNoteRequest {
        pdf: "bio/three.pdf",
        page,
        text,
        folder: "bio",
        recogniser: None,
    }
}

/// Markdown files in the stack folder, to see whether anything was written.
pub fn notes_in(dir: &Path) -> usize {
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
