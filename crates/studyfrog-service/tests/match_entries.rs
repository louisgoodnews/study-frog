#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Integration tests for `studyfrog_service::match_entries` (`Uid`, due status, familiarity, sampling).

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::match_entries::{
    MatchPairEntry, load_match_entries, sample_match_entry_round,
};
use studyfrog_service::match_pairs::{MatchFilter, MatchPairRequest, sample_match_round};
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const DAY_MS: i64 = 86_400_000;
const T0: i64 = 1_800_000_000_000;

fn write_file(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn card(uid: Uid, title: &str, front: &str, back: &str) -> String {
    format!(
        "---\nid: {}\nkind: card\ntitle: {title}\n---\n{front}\n???\n{back}\n",
        format_ulid(uid)
    )
}

fn seed_reviews(
    session: &studyfrog_service::session::VaultSession,
    uid: Uid,
    schedule: &[(Rating, i64)],
) {
    let params = params_default();
    let mut prev = None;
    for &(rating, day) in schedule {
        let (review, mem) = apply_rating(
            prev.as_ref(),
            uid,
            rating,
            UnixMs(T0 + day * DAY_MS),
            &params,
        );
        insert_review(&session.conn, &review).unwrap();
        save_mem_state(&session.conn, uid, &mem).unwrap();
        prev = Some(mem);
    }
}

#[test]
fn load_match_entries_preserves_uid_due_familiarity_and_due_first_priority() {
    let dir = std::env::temp_dir().join(format!(
        "sf_match_entries_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _guard = Dir(dir.clone());
    fs::create_dir_all(&dir).unwrap();

    write_file(
        &dir,
        "bio/_stack.md",
        &format!(
            "---\nid: {}\nkind: stack\ntitle: Biology\n---\n",
            format_ulid(Uid(1))
        ),
    );
    let uid_due = Uid(10);
    let uid_future_strong = Uid(11);
    let uid_new = Uid(12);

    write_file(
        &dir,
        "bio/a_future.md",
        &card(uid_future_strong, "Future", "Strong Term", "Strong Def"),
    );
    write_file(
        &dir,
        "bio/b_due.md",
        &card(uid_due, "Due", "Due Term", "Due Def"),
    );
    write_file(
        &dir,
        "bio/c_new.md",
        &card(uid_new, "New", "New Term", "New Def"),
    );

    let (session, _) = open_vault(dir.to_str().unwrap()).unwrap();
    // Due card: reviewed on day 0 with Again -> due immediately, low familiarity.
    seed_reviews(&session, uid_due, &[(Rating::Again, 0)]);
    // Strong future card: repeated Easy ratings -> future due_day and high familiarity.
    seed_reviews(
        &session,
        uid_future_strong,
        &[(Rating::Easy, 0), (Rating::Easy, 2), (Rating::Easy, 7)],
    );

    let now = UnixMs(T0 + 8 * DAY_MS);
    let pool = load_match_entries(
        &session,
        &MatchPairRequest {
            stack_folder: Some("bio".into()),
            filter: MatchFilter::DueFirst,
            now,
        },
    )
    .unwrap();

    assert_eq!(pool.total_candidates, 3);
    assert_eq!(pool.entries.len(), 3);
    // Due card first, future card second, unscheduled New card third under DueFirst.
    assert_eq!(pool.entries[0].uid, uid_due);
    assert!(pool.entries[0].is_due);
    assert_eq!(pool.entries[1].uid, uid_future_strong);
    assert!(!pool.entries[1].is_due);
    assert!(pool.entries[1].familiarity.is_some_and(|f| f >= 0.5));
    assert_eq!(pool.entries[2].uid, uid_new);
    assert!(!pool.entries[2].is_due);
    assert_eq!(pool.entries[2].familiarity, None);
    // Due item + unstudied New item count as due_or_weak (2 of 3).
    assert_eq!(pool.due_or_weak_count, 2);

    let top_one = sample_match_entry_round(&pool.entries, 1, 123, MatchFilter::DueFirst);
    assert_eq!(top_one.len(), 1);
    assert_ne!(top_one[0].uid, uid_new);

    let round = sample_match_entry_round(&pool.entries, 2, 123, MatchFilter::DueFirst);
    assert_eq!(round.len(), 2);
}

#[test]
fn sample_round_saturates_large_count_without_overflow_or_wrap() {
    let entries = vec![
        MatchPairEntry {
            uid: Uid(20),
            prompt: "P1".into(),
            answer: "A1".into(),
            is_due: true,
            familiarity: Some(0.2),
        },
        MatchPairEntry {
            uid: Uid(21),
            prompt: "P2".into(),
            answer: "A2".into(),
            is_due: false,
            familiarity: None,
        },
    ];
    let pairs: Vec<(String, String)> = entries
        .iter()
        .map(|e| (e.prompt.clone(), e.answer.clone()))
        .collect();

    for count in [usize::MAX, (usize::MAX / 2) + 1] {
        for filter in [MatchFilter::DueFirst, MatchFilter::LeastFamiliar] {
            let sampled_entries = sample_match_entry_round(&entries, count, 7, filter);
            assert_eq!(sampled_entries.len(), entries.len());

            let sampled_pairs = sample_match_round(&pairs, count, 7, filter);
            assert_eq!(sampled_pairs.len(), pairs.len());
        }
    }
}
