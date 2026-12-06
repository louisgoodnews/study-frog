#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault and helpers for the document tests.

use std::fs;
use std::path::PathBuf;

use studyfrog_md::doc::Doc;

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub const NOTE: &str = "---\nid: 0000000000000000000000000A\nkind: note\ntitle: Alpha\ncolour: red   # keep me\nfavourite: [a, b]\n---\nHello [[Beta]]\n";

pub fn vault(label: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-doc-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("s")).unwrap();
    fs::write(
        dir.join("s/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: S\n---\n",
    )
    .unwrap();
    fs::write(dir.join("s/alpha.md"), NOTE).unwrap();
    fs::write(
        dir.join("s/beta.md"),
        "---\nid: 0000000000000000000000000B\nkind: note\ntitle: Beta\n---\n",
    )
    .unwrap();
    Dir(dir)
}

pub fn edited(doc: &Doc) -> Doc {
    let Doc::Note(n) = doc else {
        panic!("not a note")
    };
    let mut n = n.clone();
    n.meta.title = "Alpha (edited)".into();
    n.body = "Edited body [[Beta]]\n".into();
    Doc::Note(n)
}
