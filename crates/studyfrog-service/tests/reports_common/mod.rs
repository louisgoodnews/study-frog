#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault for the report tests.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub const DAY: i64 = 86_400_000;
pub const T0: i64 = 1_800_000_000_000;

pub fn vault(label: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-rep-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let text = format!(
        "---\nid: {}\nkind: card\ntitle: C\n---\nq\n???\na\n",
        format_ulid(Uid(10))
    );
    fs::write(dir.join("c.md"), text).unwrap();
    Dir(dir)
}
