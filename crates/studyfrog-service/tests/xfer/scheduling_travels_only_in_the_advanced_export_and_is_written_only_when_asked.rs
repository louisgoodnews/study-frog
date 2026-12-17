use super::*;

#[test]
pub(super) fn scheduling_travels_only_in_the_advanced_export_and_is_written_only_when_asked() {
    let (_a, s) = source("sched-src");
    for (i, rating) in [Rating::Good, Rating::Good, Rating::Easy]
        .into_iter()
        .enumerate()
    {
        let r = Review {
            item: Uid(0xA),
            rating,
            at: UnixMs(1_700_000_000_000 + i as i64 * 86_400_000 * 3),
            elapsed_days: 3.0,
        };
        insert_review(&s.conn, &r).unwrap();
    }
    let plain = to_json(&export_bundle(&s, None, false).unwrap(), "x");
    assert!(!plain.contains("\"reviews\""));
    let advanced = to_json(&export_bundle(&s, None, true).unwrap(), "x");
    let b = from_json(&advanced).unwrap();
    assert_eq!(
        b.items
            .iter()
            .find(|i| i.id == Some(Uid(0xA)))
            .unwrap()
            .reviews
            .len(),
        3
    );

    let (_d, mut t) = vault("sched-dst");
    apply_import(&mut t, &b, None, (Policy::Skip, false), ids()).unwrap();
    assert!(
        load_mem_state(&t.conn, Uid(0xA)).unwrap().is_none(),
        "left out when the box is not ticked"
    );
    let (_d2, mut u) = vault("sched-dst2");
    apply_import(&mut u, &b, None, (Policy::Skip, true), ids()).unwrap();
    assert!(
        load_mem_state(&u.conn, Uid(0xA)).unwrap().is_some(),
        "the schedule is rebuilt from the reviews"
    );
}

#[test]
pub(super) fn the_dry_run_writes_nothing_and_duplicates_follow_the_chosen_policy() {
    let (_a, s) = source("dup-src");
    let mut b = export_bundle(&s, None, false).unwrap();
    let (_d, mut t) = vault("dup-dst");
    apply_import(&mut t, &b, None, (Policy::Skip, false), ids()).unwrap();
    let before = titles(&t);

    b.items[0].answer = "changed".to_owned();
    b.items.push(studyfrog_service::xfer_model::item(
        studyfrog_core::plan::ItemKind::Card,
        "maths",
        "",
        "x",
    ));
    let plan = plan_import(&t, &b, None).unwrap();
    assert_eq!(counts(&plan), (0, 4, 1), "{:?}", plan.lines);
    assert!(matches!(&plan.lines[0].verdict, Verdict::Duplicate(p) if p == "french/bonjour.md"));
    assert_eq!(titles(&t), before, "a dry run writes nothing");

    let skip = apply_import(&mut t, &b, None, (Policy::Skip, false), ids()).unwrap();
    assert_eq!((skip.created, skip.replaced, skip.skipped), (0, 0, 5));
    assert!(
        !fs::read_to_string(t.root.join("french/bonjour.md"))
            .unwrap()
            .contains("changed")
    );
    let replace = apply_import(&mut t, &b, None, (Policy::Replace, false), ids()).unwrap();
    assert_eq!((replace.created, replace.replaced), (0, 4));
    assert!(
        fs::read_to_string(t.root.join("french/bonjour.md"))
            .unwrap()
            .contains("changed")
    );
    let both = apply_import(&mut t, &b, None, (Policy::KeepBoth, false), ids()).unwrap();
    assert_eq!(both.created, 4);
    assert_eq!(titles(&t).len(), before.len() + 4);
}
