#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault for the interchange format tests.

use std::fs;
use std::path::PathBuf;

use studyfrog_service::session::{VaultSession, open_vault};

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn source(label: &str) -> (Dir, VaultSession) {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-formats-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let w = |p: &str, t: &str| {
        let f = dir.join(p);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, t).unwrap();
    };
    w(
        "french/_stack.md",
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n---\nAll about French.\n",
    );
    w(
        "french/verbs/_stack.md",
        "---\nid: 00000000000000000000000002\nkind: stack\ntitle: Verbs\n---\n",
    );
    w(
        "french/card.md",
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Bonjour\ntags: [greeting]\nreferenced_by: [00000000000000000000000002]\nstatus: learning\n---\nHello\n???\nBonjour\n",
    );
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}
