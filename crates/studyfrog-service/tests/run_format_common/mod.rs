#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault and clock for the run format tests.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::create::IdSource;

pub const NOW: UnixMs = UnixMs(1_800_000_000_000);

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Three items: a card with a gap, a plain card and a note with a gap.
pub fn vault(label: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-format-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let card = |id: u128, body: &str| {
        format!(
            "---\nid: {}\nkind: card\ntitle: C{id}\n---\n{body}",
            studyfrog_md::ulid::format_ulid(Uid(id))
        )
    };
    fs::write(
        dir.join("gap.md"),
        card(1, "Capital of {{c1::France}}\n???\nParis\n"),
    )
    .unwrap();
    fs::write(
        dir.join("plain.md"),
        card(2, "Plain front\n???\nplain back\n"),
    )
    .unwrap();
    let note = format!(
        "---\nid: {}\nkind: note\ntitle: N3\n---\nNote with {{{{c1::gap}}}} inside\n",
        studyfrog_md::ulid::format_ulid(Uid(3))
    );
    fs::write(dir.join("note.md"), note).unwrap();
    Dir(dir)
}

pub fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: NOW.0 as u64,
        random: [n; 10],
    }
}
