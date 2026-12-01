#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The format comparison in the run engine (STORY-0260): items are presented in their seeded assignment, the first try
//! is logged with its format and time, and the delayed recall once, after the scheduler's due date. Off by default.

mod analytics_common;
mod format_run_common;

use std::collections::{HashMap, HashSet};

use analytics_common::*;
use format_run_common::outcomes;
use studyfrog_core::format_compare::{ComparedFormat, compared_format_name, presented_format};
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::review::Rating;
use studyfrog_core::run::{Run, RunMode};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, Input};
use studyfrog_rehearsal::session::{ItemPhase, Session, current_item, session_new};
use studyfrog_rehearsal::step::step;
use studyfrog_service::create::IdSource;
use studyfrog_service::day::day_from;
use studyfrog_service::format_compare::{run_formats_of, set_format_comparison};
use studyfrog_service::rating_timing::RatingTiming;
use studyfrog_service::rehearse::{record_step, start_run, step_context};
use studyfrog_service::session::{VaultSession, current_settings};
use studyfrog_store::format_compare::load_assignments;

const NOW_MS: i64 = T0 + 10 * 3_600_000;
const LATENCY_MS: u32 = 1234;

fn cards() -> Vec<Card<'static>> {
    (0..24u128)
        .map(|i| (100 + i, "chem", "Card", "Question?\n???\nAnswer"))
        .collect()
}

fn start(s: &VaultSession, at_ms: i64) -> Run {
    start_run(
        s,
        plan_spaced(),
        RunMode::Flip,
        UnixMs(at_ms),
        day_from(UnixMs(at_ms - at_ms.rem_euclid(DAY))),
        IdSource {
            now_ms: at_ms as u64,
            random: [7; 10],
        },
    )
    .unwrap()
}

/// Run every item of `run` to its rating. The first rating of each item is `rate(item)`; the run's ratings are
/// timed at `LATENCY_MS` to the first response.
fn run_all(
    s: &mut VaultSession,
    run: &Run,
    at_ms: i64,
    mut rate: impl FnMut(Uid) -> Rating,
) -> Session {
    let settings = current_settings(s);
    let mut session = session_new(run.clone());
    session.formats = run_formats_of(s, run.uid).unwrap();
    let timing = RatingTiming {
        answer_ms: 1,
        expected_ms: 1,
        latency_ms: LATENCY_MS,
        dwell_ms: 1,
        text_words: 3,
        semantic: None,
    };
    let mut t = 0u32;
    let out = step(
        &mut session,
        Input {
            t_ms: t,
            action: Action::Start,
        },
    )
    .unwrap();
    record_step(
        &mut s.conn,
        &step_context(&session),
        &out,
        UnixMs(at_ms),
        &settings,
    )
    .unwrap();
    for _ in 0..500 {
        let Some(item) = current_item(&session) else {
            break;
        };
        t += 2000;
        let action = match session.phase {
            ItemPhase::Shown => Action::Flip,
            _ => Action::Rate(rate(item)),
        };
        let rated = matches!(action, Action::Rate(_));
        let out = step(&mut session, Input { t_ms: t, action }).unwrap();
        let mut ctx = step_context(&session);
        if rated {
            ctx.timing = Some(timing);
        }
        record_step(&mut s.conn, &ctx, &out, UnixMs(at_ms), &settings).unwrap();
    }
    session
}

#[test]
fn a_deck_without_the_switch_compares_nothing() {
    let (_d, s) = vault("run-fmt-off", &[("chem", 1, "Chemistry")], &cards());
    let run = start(&s, NOW_MS);
    assert!(!run.queue.is_empty());
    assert!(run_formats_of(&s, run.uid).unwrap().is_empty());
    assert!(outcomes(&s, "first_try").is_empty());
}

#[test]
fn each_item_is_presented_in_its_seeded_assignment() {
    let (_d, mut s) = vault("run-fmt-on", &[("chem", 1, "Chemistry")], &cards());
    set_format_comparison(&mut s, "chem", true).unwrap();
    let run = start(&s, NOW_MS);
    let formats = run_formats_of(&s, run.uid).unwrap();
    let assigned: HashMap<Uid, _> = load_assignments(&s.conn, "chem")
        .unwrap()
        .into_iter()
        .map(|a| (a.item, a))
        .collect();

    assert!(!formats.is_empty(), "some queued items are compared");
    let mut expected = 0;
    for item in &run.queue {
        let a = assigned.get(item).expect("every queued item is assigned");
        assert_eq!(a.seed, run.plan.seed, "the logged seed is the run's seed");
        match presented_format(a.format, false) {
            Some(f) => {
                expected += 1;
                assert_eq!(formats.get(item), Some(&f), "item {item:?}");
            }
            None => assert!(!formats.contains_key(item), "item {item:?} is not compared"),
        }
    }
    assert_eq!(formats.len(), expected);
    assert!(formats.values().all(|f| *f != ComparedFormat::Match));
}

#[test]
fn the_first_try_is_logged_per_item_with_its_format_and_time() {
    let (_d, mut s) = vault("run-fmt-first", &[("chem", 1, "Chemistry")], &cards());
    set_format_comparison(&mut s, "chem", true).unwrap();
    let run = start(&s, NOW_MS);
    let formats = run_formats_of(&s, run.uid).unwrap();
    let failing = run.queue[0];
    let mut failed = HashSet::new();
    run_all(&mut s, &run, NOW_MS, |item| {
        if item == failing && failed.insert(item) {
            Rating::Again
        } else {
            Rating::Good
        }
    });

    let rows = outcomes(&s, "first_try");
    assert_eq!(
        rows.len(),
        formats.len(),
        "one first try per compared item, though one was requeued"
    );
    for (item, format, correct, latency, run_uid) in &rows {
        let item = Uid(*item);
        assert_eq!(
            Some(format.as_str()),
            formats.get(&item).map(|f| compared_format_name(*f))
        );
        assert_eq!(*latency, Some(i64::from(LATENCY_MS)));
        assert_eq!(*run_uid, Some(run.uid.0));
        assert_eq!(*correct == 1, item != failing, "item {item:?}");
    }
}

#[test]
fn the_delayed_recall_is_logged_once_after_the_scheduled_due_date() {
    let (_d, mut s) = vault("run-fmt-delayed", &[("chem", 1, "Chemistry")], &cards());
    set_format_comparison(&mut s, "chem", true).unwrap();
    let first = start(&s, NOW_MS);
    run_all(&mut s, &first, NOW_MS, |_| Rating::Good);
    let first_tries = outcomes(&s, "first_try").len();
    assert!(first_tries > 0);

    // Before the scheduler's due date: no delayed recall.
    let early = start(&s, NOW_MS + 60_000);
    run_all(&mut s, &early, NOW_MS + 60_000, |_| Rating::Good);
    assert!(
        outcomes(&s, "delayed").is_empty(),
        "nothing is due a minute later"
    );

    // After the due date, in a later run: each first-tried item's recall is logged once, with its run.
    let first_formats = run_formats_of(&s, first.uid).unwrap();
    let later_at = NOW_MS + 400 * DAY;
    let later = start(&s, later_at);
    let later_formats = run_formats_of(&s, later.uid).unwrap();
    run_all(&mut s, &later, later_at, |_| Rating::Easy);
    // Only items first tried in the first run can have a delayed recall; items new to the later run get a first try.
    let recalled: Vec<Uid> = later_formats
        .keys()
        .copied()
        .filter(|i| first_formats.contains_key(i))
        .collect();
    assert!(!recalled.is_empty(), "the scheduler brought items back");
    let delayed = outcomes(&s, "delayed");
    assert_eq!(delayed.len(), recalled.len());
    for (item, format, _, latency, run_uid) in &delayed {
        assert_eq!(
            Some(format.as_str()),
            later_formats
                .get(&Uid(*item))
                .map(|f| compared_format_name(*f))
        );
        assert_eq!(
            *latency,
            Some(i64::from(LATENCY_MS)),
            "a delayed recall logs the time its run measured"
        );
        assert_eq!(*run_uid, Some(later.uid.0));
    }

    // A third run long after still logs nothing more: one delayed recall per item.
    let last = start(&s, NOW_MS + 800 * DAY);
    run_all(&mut s, &last, NOW_MS + 800 * DAY, |_| Rating::Good);
    assert_eq!(outcomes(&s, "delayed").len(), delayed.len());
}
