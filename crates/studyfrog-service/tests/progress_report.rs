#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The progress metrics read from a real vault's history, and the prompt built from them.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::progress_prompt::{context_of, prompt_of};
use studyfrog_service::progress_report::progress_metrics;
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const DAY: i64 = 86_400_000;
const NOON: i64 = 1_800_000_000_000 - (1_800_000_000_000 % DAY) + 12 * 3_600_000;

fn vault(label: &str) -> (Dir, VaultSession) {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-progress-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("deck")).unwrap();
    let id = |n: u128| format_ulid(Uid(n));
    fs::write(
        dir.join("deck/_stack.md"),
        format!("---\nid: {}\nkind: stack\ntitle: Deck\n---\n", id(1)),
    )
    .unwrap();
    for n in [10, 11, 12] {
        let text = format!(
            "---\nid: {}\nkind: card\ntitle: C{n}\n---\nq\n???\na\n",
            id(n)
        );
        fs::write(dir.join(format!("deck/c{n}.md")), text).unwrap();
    }
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

fn review(s: &VaultSession, item: u128, at: i64) {
    let (r, mem) = apply_rating(None, Uid(item), Rating::Good, UnixMs(at), &params_default());
    insert_review(&s.conn, &r).unwrap();
    save_mem_state(&s.conn, Uid(item), &mem).unwrap();
}

#[test]
fn metrics_count_the_real_vault_and_the_prompt_quotes_them() {
    let (_d, s) = vault("counts");
    review(&s, 10, NOON - 30 * DAY); // long overdue, so due now
    let m = progress_metrics(&s, UnixMs(NOON)).unwrap();
    assert_eq!(m.reviews_total, 1);
    assert_eq!(m.due_now, 1);
    assert_eq!(m.new_items, 2, "two cards were never reviewed");
    let text = context_of(&m);
    assert!(text.contains("Reviews: 1 in total"), "{text}");
    assert!(text.contains("Due now: 1 items are waiting"), "{text}");
    assert!(prompt_of(&m).contains("## Study data"));
}

#[test]
fn an_empty_vault_reports_nothing_measured_yet() {
    let (_d, s) = vault("empty");
    let m = progress_metrics(&s, UnixMs(NOON)).unwrap();
    assert_eq!(m.reviews_total, 0);
    assert!(m.recall_percent.is_none());
    assert!(context_of(&m).contains("Remembering: not measured yet"));
}
