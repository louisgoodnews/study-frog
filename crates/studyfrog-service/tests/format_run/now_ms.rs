use super::*;

pub(super) const NOW_MS: i64 = T0 + 10 * 3_600_000;

pub(super) const LATENCY_MS: u32 = 1234;

pub(super) fn cards() -> Vec<Card<'static>> {
    (0..24u128)
        .map(|i| (100 + i, "chem", "Card", "Question?\n???\nAnswer"))
        .collect()
}

pub(super) fn start(s: &VaultSession, at_ms: i64) -> Run {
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
pub(super) fn run_all(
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
pub(super) fn a_deck_without_the_switch_compares_nothing() {
    let (_d, s) = vault("run-fmt-off", &[("chem", 1, "Chemistry")], &cards());
    let run = start(&s, NOW_MS);
    assert!(!run.queue.is_empty());
    assert!(run_formats_of(&s, run.uid).unwrap().is_empty());
    assert!(outcomes(&s, "first_try").is_empty());
}

#[test]
pub(super) fn each_item_is_presented_in_its_seeded_assignment() {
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
