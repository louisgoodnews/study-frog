#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault and save requests for the PDF operation tests.

#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
pub mod pdfmake;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use studyfrog_pdf::edit::PageSpec;
use studyfrog_pdf::text::pdf_page_text;
use studyfrog_service::pdf_ops::SaveRequest;
use studyfrog_service::session::{VaultSession, open_vault};

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn session(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-ops-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("bio")).unwrap();
    fs::write(dir.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub fn step(source: usize, page: usize, rotate: i32) -> PageSpec {
    PageSpec {
        source,
        page,
        rotate,
    }
}

pub fn first_word(path: &std::path::Path, page: usize) -> String {
    let b = Arc::new(fs::read(path).unwrap());
    pdf_page_text(&b, page).unwrap().words[0].text.clone()
}

pub fn request(out: &str, plan: Vec<PageSpec>) -> SaveRequest {
    SaveRequest {
        sources: vec!["bio/three.pdf".into()],
        plan,
        out: out.into(),
        marks: Vec::new(),
        props: None,
    }
}
