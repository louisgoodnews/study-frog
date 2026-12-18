use super::*;

#[test]
pub(super) fn the_first_try_is_logged_per_item_with_its_format_and_time() {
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
pub(super) fn the_delayed_recall_is_logged_once_after_the_scheduled_due_date() {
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
