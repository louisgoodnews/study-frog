#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault with one single-choice and one multiple-select card.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::session::{VaultSession, open_vault};

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A vault with one single-choice card (correct: Mitochondrion) and one multiple-select card
/// (correct: Whale and Bat).
pub fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-choice-answer-{label}-{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let id = |n: u128| format_ulid(Uid(n));
    let files = [
        (
            "single.md",
            format!(
                "---\nid: {}\nkind: card\ntitle: ATP\n---\nWhich organelle makes ATP?\n- [ ] Ribosome\n- [x] Mitochondrion\n- [ ] Golgi apparatus\n???\nMitochondrion\n",
                id(20)
            ),
        ),
        (
            "multiple.md",
            format!(
                "---\nid: {}\nkind: card\ntitle: Mammals\n---\nWhich are mammals?\n- [x] Whale\n- [ ] Shark\n- [x] Bat\n???\nWhale and bat\n",
                id(21)
            ),
        ),
    ];
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
    let (session, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), session)
}

pub const SINGLE: Uid = Uid(20);
pub const MULTIPLE: Uid = Uid(21);
