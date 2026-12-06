#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault and reviews for the achievement tests.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::schedule::apply_rating;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub const DAY: i64 = 86_400_000;
pub const T0: i64 = 1_800_000_000_000;

pub fn vault(label: &str, extra: Option<&str>) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-ach-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("deck")).unwrap();
    let id = |n: u128| format_ulid(Uid(n));
    fs::write(
        dir.join("deck/_stack.md"),
        format!("---\nid: {}\nkind: stack\ntitle: Deck\n---\n", id(1)),
    )
    .unwrap();
    for n in [10, 11] {
        let text = format!(
            "---\nid: {}\nkind: card\ntitle: C{n}\n---\nq\n???\na\n",
            id(n)
        );
        fs::write(dir.join(format!("deck/c{n}.md")), text).unwrap();
    }
    if let Some(text) = extra {
        fs::write(dir.join("achievements.toml"), text).unwrap();
    }
    Dir(dir)
}

pub fn review(s: &studyfrog_service::session::VaultSession, item: u128, rating: Rating, day: i64) {
    let (r, mem) = apply_rating(
        None,
        Uid(item),
        rating,
        UnixMs(T0 + day * DAY),
        &params_default(),
    );
    insert_review(&s.conn, &r).unwrap();
    save_mem_state(&s.conn, Uid(item), &mem).unwrap();
}
