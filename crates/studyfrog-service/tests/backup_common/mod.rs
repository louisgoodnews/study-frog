//! Scratch folders and a sample vault for the backup tests.

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

pub fn scratch(label: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("studyfrog-backup-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

pub fn make_vault(base: &Path) -> PathBuf {
    let v = base.join("my vault");
    fs::create_dir_all(v.join("deck")).unwrap();
    fs::create_dir_all(v.join("assets")).unwrap();
    let id = |n: u128| format_ulid(Uid(n));
    fs::write(
        v.join("deck/_stack.md"),
        format!("---\nid: {}\nkind: stack\ntitle: Deck\n---\n", id(1)),
    )
    .unwrap();
    fs::write(
        v.join("deck/c1.md"),
        format!(
            "---\nid: {}\nkind: card\ntitle: C1\n---\nq\n???\na\n",
            id(2)
        ),
    )
    .unwrap();
    fs::write(v.join("assets/p.png"), vec![7_u8; 1000]).unwrap();
    fs::write(v.join("subjects.toml"), "").unwrap();
    v
}
