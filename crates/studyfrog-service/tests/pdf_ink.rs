#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Strokes beside a PDF: saved atomically, loaded again, removed with the last stroke, moved on rename,
//! and the PDF bytes never change.

#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_service::pdf_ink::{load_ink, save_ink};
use studyfrog_service::pdf_library::rename_pdf;
use studyfrog_service::session::{VaultSession, open_vault};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn session(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-ink-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("bio")).unwrap();
    fs::write(dir.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

fn stroke(id: u32, page: usize) -> Stroke {
    Stroke {
        id,
        page,
        color: "black".into(),
        width: 1.5,
        points: vec![
            InkPoint {
                x: 72.0,
                y: 110.5,
                ms: None,
            },
            InkPoint {
                x: 140.25,
                y: 118.0,
                ms: Some(16),
            },
        ],
        pointer: None,
    }
}

fn sha(bytes: &[u8]) -> Vec<u8> {
    Sha256::digest(bytes).to_vec()
}

#[test]
fn strokes_are_saved_beside_the_pdf_loaded_again_and_the_pdf_bytes_do_not_change() {
    let (dir, s) = session("save");
    let pdf = dir.0.join("bio/three.pdf");
    let before = sha(&fs::read(&pdf).unwrap());
    assert!(load_ink(&s, "bio/three.pdf").unwrap().is_empty());
    let strokes = vec![stroke(1, 1), stroke(2, 2)];
    save_ink(&s, "bio/three.pdf", &strokes, 3).unwrap();
    let side = dir.0.join("bio/three.pdf.ink.toml");
    assert!(side.exists());
    assert!(!dir.0.join("bio/three.pdf.ink.toml.tmp").exists());
    let text = fs::read_to_string(&side).unwrap();
    assert!(text.contains("pdf_pages = 3"), "{text}");
    assert_eq!(load_ink(&s, "bio/three.pdf").unwrap(), strokes);
    assert_eq!(sha(&fs::read(&pdf).unwrap()), before, "the PDF changed");
}

#[test]
fn the_ink_file_is_removed_when_the_last_stroke_goes() {
    let (dir, s) = session("empty");
    save_ink(&s, "bio/three.pdf", &[stroke(1, 1)], 3).unwrap();
    save_ink(&s, "bio/three.pdf", &[], 3).unwrap();
    assert!(!dir.0.join("bio/three.pdf.ink.toml").exists());
    save_ink(&s, "bio/three.pdf", &[], 3).unwrap();
}

#[test]
fn a_damaged_ink_file_is_reported_with_its_line() {
    let (dir, s) = session("damaged");
    fs::write(
        dir.0.join("bio/three.pdf.ink.toml"),
        "version = 1\n[[stroke]\nid = 1\n",
    )
    .unwrap();
    let e = load_ink(&s, "bio/three.pdf").unwrap_err().to_string();
    assert!(e.contains("line"), "{e}");
}

#[test]
fn a_rename_in_the_app_moves_the_ink_file_too() {
    let (dir, s) = session("rename");
    save_ink(&s, "bio/three.pdf", &[stroke(1, 1)], 3).unwrap();
    rename_pdf(&s, "bio/three.pdf", "four.pdf").unwrap();
    assert!(dir.0.join("bio/four.pdf.ink.toml").exists());
    assert!(!dir.0.join("bio/three.pdf.ink.toml").exists());
}
