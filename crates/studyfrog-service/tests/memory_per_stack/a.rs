use super::*;

pub(super) const A: Uid = Uid(1);

pub(super) const B: Uid = Uid(2);

pub(super) const CARD: Uid = Uid(100);

/// Stacks A and B; the card sits in A and is referenced by B. B keeps a higher retention, so it asks for shorter steps.
pub(super) fn two_stacks() -> Env {
    let mut env = common::env_with(None);
    let id = |n: u128| format_ulid(Uid(n));
    let w = |p: &str, t: String| fs::write(env.dir.join(p), t).unwrap();
    fs::create_dir_all(env.dir.join("b")).unwrap();
    w(
        "b/_stack.md",
        format!("---\nid: {}\nkind: stack\ntitle: Beta\n---\n", id(2)),
    );
    w("b/_stack.toml", "request_retention = 0.97\n".to_owned());
    w(
        "deck/shared.md",
        format!(
            "---\nid: {}\nkind: card\ntitle: Shared\nreferenced_by: [{}]\n---\nq\n???\na\n",
            id(100),
            id(2)
        ),
    );
    reindex(&mut env.conn, &env.dir).unwrap();
    env
}

pub(super) fn plan_over(stacks: &[Uid]) -> studyfrog_core::plan::RunPlan {
    let mut plan = plan_spaced();
    plan.filter.stacks = stacks.to_vec();
    plan.filter.kinds = vec![];
    plan
}

pub(super) fn rate_card_in(
    env: &mut Env,
    run: u128,
    stacks: &[Uid],
    rating: studyfrog_core::review::Rating,
) {
    let mut r = build(env, plan_over(stacks), run, NOW);
    r.queue.retain(|u| *u == CARD);
    assert_eq!(r.queue, [CARD], "the card is in the run");
    let mut session = started(env, r);
    drive(env, &mut session, NOW, script(&[rating]));
}

pub(super) fn due(env: &Env, stack: Uid) -> Option<UnixMs> {
    load_mem_state_in(&env.conn, (CARD, stack))
        .unwrap()
        .map(|m| m.due)
}

#[test]
pub(super) fn a_run_of_one_stack_leaves_the_other_stacks_schedule_alone() {
    let mut env = two_stacks();
    rate_card_in(&mut env, 1, &[A], Good);
    assert!(due(&env, A).is_some(), "A remembers the rating");
    assert_eq!(due(&env, B), None, "B has not seen the card");
    assert_eq!(
        load_reviews_timed_in(&env.conn, (CARD, A)).unwrap().len(),
        1
    );
    assert!(
        load_reviews_timed_in(&env.conn, (CARD, B))
            .unwrap()
            .is_empty()
    );
}

#[test]
pub(super) fn each_stack_schedules_the_card_by_its_own_settings_and_shows_it_on_its_own_day() {
    let mut env = two_stacks();
    rate_card_in(&mut env, 1, &[A, B], Good);
    let (da, db) = (due(&env, A).unwrap(), due(&env, B).unwrap());
    assert!(
        db.0 < da.0,
        "B asks for a higher retention, so its step is shorter: {db:?} < {da:?}"
    );
    assert_eq!(
        load_reviews_timed_in(&env.conn, (CARD, A)).unwrap().len(),
        1
    );
    assert_eq!(
        load_reviews_timed_in(&env.conn, (CARD, B)).unwrap().len(),
        1
    );

    let all = load_stack_schedules(&env.conn, |_| Scheduler::Fsrs).unwrap();
    assert_eq!(all[&(CARD, A)].due, da);
    assert_eq!(all[&(CARD, B)].due, db);

    // Later, on the day between the two: due in B only.
    let between = UnixMs((da.0 + db.0) / 2);
    let queue_at = |env: &Env, stacks: &[Uid]| {
        let mut plan = plan_over(stacks);
        plan.order = studyfrog_core::plan::Order::Due;
        build(env, plan, 9, between).queue.contains(&CARD)
    };
    assert!(!queue_at(&env, &[A]), "not yet due in A");
    assert!(queue_at(&env, &[B]), "due in B");
    assert!(queue_at(&env, &[A, B]), "due in any of them, queued once");
}

#[test]
pub(super) fn rating_in_one_stack_does_not_move_the_other_and_a_set_due_date_stays_put() {
    let mut env = two_stacks();
    rate_card_in(&mut env, 1, &[A, B], Good);
    let before_b = load_mem_state_in(&env.conn, (CARD, B)).unwrap().unwrap();
    // A later run of A alone, a day after, with a lapse.
    // An early review: library order, but the schedule is still updated.
    let mut early = plan_over(&[A]);
    early.order = studyfrog_core::plan::Order::Sequential;
    let mut r = build(&env, early, 2, UnixMs(NOW.0 + DAY));
    r.queue.retain(|u| *u == CARD);
    let mut s = started(&env, r);
    drive(&mut env, &mut s, UnixMs(NOW.0 + DAY), script(&[Again]));
    assert_eq!(
        load_mem_state_in(&env.conn, (CARD, B)).unwrap().unwrap(),
        before_b
    );
    assert_eq!(
        load_reviews_timed_in(&env.conn, (CARD, A)).unwrap().len(),
        2
    );
    assert_eq!(
        load_reviews_timed_in(&env.conn, (CARD, B)).unwrap().len(),
        1
    );
    let dues = load_dues_in(&env.conn, (CARD, B)).unwrap();
    assert_eq!(dues.fsrs, Some(before_b.due.0));
}
