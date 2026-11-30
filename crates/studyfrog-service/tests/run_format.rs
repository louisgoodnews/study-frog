#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Run formats (STORY-0259): the cloze-only filter, the format a run stores, and a match round stored as a run.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::plan::{ScheduleEffect, plan_sequential};
use studyfrog_core::run::{RunMode, RunState};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::create::IdSource;
use studyfrog_service::day::day_from;
use studyfrog_service::match_run::{MatchPair, MatchRound, record_round};
use studyfrog_service::rehearse::start_run;
use studyfrog_service::run_history::{format_label, run_history};
use studyfrog_service::session::open_vault;
use studyfrog_store::overview::load_indexed_items;
use studyfrog_store::reports::load_review_history;
use studyfrog_store::runs::load_run;

const NOW: UnixMs = UnixMs(1_800_000_000_000);

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Three items: a card with a gap, a plain card and a note with a gap.
fn vault(label: &str) -> Dir {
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

fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: NOW.0 as u64,
        random: [n; 10],
    }
}

#[test]
fn the_cloze_filter_runs_only_items_with_gaps_and_the_index_marks_them() {
    let d = vault("cloze");
    let (session, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let flags: Vec<(Uid, bool)> = load_indexed_items(&session.conn)
        .unwrap()
        .iter()
        .map(|i| (i.uid, i.cloze))
        .collect();
    assert!(
        flags.contains(&(Uid(1), true)),
        "the card with a gap is marked"
    );
    assert!(flags.contains(&(Uid(2), false)), "the plain card is not");
    assert!(
        flags.contains(&(Uid(3), true)),
        "the note with a gap is marked"
    );

    let mut plan = plan_sequential();
    plan.filter.cloze_only = true;
    let cloze = start_run(&session, plan, RunMode::Flip, NOW, day_from(NOW), ids(1)).unwrap();
    let mut queue = cloze.queue.clone();
    queue.sort();
    assert_eq!(queue, [Uid(1), Uid(3)], "only the gap items are queued");

    let all = start_run(
        &session,
        plan_sequential(),
        RunMode::Flip,
        NOW,
        day_from(NOW),
        ids(2),
    )
    .unwrap();
    assert_eq!(
        all.queue.len(),
        3,
        "without the choice every item is queued"
    );
}

#[test]
fn the_format_of_a_run_is_stored_with_its_row() {
    let d = vault("stored");
    let (session, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let mut plan = plan_sequential();
    plan.filter.cloze_only = true;
    let run = start_run(&session, plan, RunMode::Answer, NOW, day_from(NOW), ids(3)).unwrap();
    let stored = load_run(&session.conn, run.uid).unwrap().unwrap();
    assert_eq!(stored.mode, RunMode::Answer);
    assert!(
        stored.plan.filter.cloze_only,
        "the cloze choice is read back"
    );
}

#[test]
fn a_match_round_is_stored_as_a_practice_run_that_reports_read() {
    let d = vault("match");
    let (session, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let round = MatchRound {
        pairs: vec![
            MatchPair {
                item: Uid(1),
                first_try: true,
            },
            MatchPair {
                item: Uid(2),
                first_try: false,
            },
        ],
        elapsed_ms: 42_000,
    };
    let uid = record_round(&session.conn, &round, NOW, ids(4)).unwrap();

    let stored = load_run(&session.conn, uid).unwrap().unwrap();
    assert_eq!(stored.mode, RunMode::Match);
    assert_eq!(stored.state, RunState::Finished);
    assert_eq!(stored.queue, [Uid(1), Uid(2)]);
    assert_eq!(stored.plan.effect, ScheduleEffect::PracticeOnly);

    let history = run_history(&session.conn).unwrap();
    let row = history.iter().find(|r| r.uid == uid).unwrap();
    assert_eq!(row.mode, RunMode::Match);
    assert_eq!((row.rated, row.skipped, row.used_ms), (2, 0, 42_000));
    assert_eq!(format_label(row.mode, row.cloze), "Match (recognition)");

    assert!(
        load_review_history(&session.conn).unwrap().is_empty(),
        "a match round writes no review, so the schedule does not move"
    );
}

#[test]
fn the_reports_name_a_cloze_run() {
    assert_eq!(format_label(RunMode::Flip, true), "Cloze (retrieval)");
    assert_eq!(format_label(RunMode::Answer, true), "Cloze (retrieval)");
    assert_eq!(format_label(RunMode::Answer, false), "Type (retrieval)");
    assert_eq!(format_label(RunMode::Exam, false), "Exam (retrieval)");
    assert_eq!(format_label(RunMode::Exam, true), "Exam (retrieval)");
    assert_eq!(format_label(RunMode::Match, false), "Match (recognition)");
    assert_eq!(format_label(RunMode::Flip, false), "Flip (retrieval)");
}
