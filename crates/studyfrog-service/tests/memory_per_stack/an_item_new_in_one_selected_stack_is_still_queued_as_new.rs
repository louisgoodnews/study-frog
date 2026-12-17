use super::*;

#[test]
pub(super) fn an_item_new_in_one_selected_stack_is_still_queued_as_new() {
    let mut env = two_stacks();
    rate_card_in(&mut env, 1, &[A], Good);
    let far = UnixMs(NOW.0 - 1);
    // Scheduled far ahead in A, never seen in B: a run over both still offers it, because it is new in B.
    save_mem_state_in(
        &env.conn,
        (CARD, A),
        &StoredMem {
            state: MemState {
                stability: 30.0,
                difficulty: 5.0,
            },
            due: UnixMs(NOW.0 + 30 * DAY),
            last_review: far,
        },
    )
    .unwrap();
    let mut plan = plan_over(&[A, B]);
    plan.order = studyfrog_core::plan::Order::Due;
    assert!(build(&env, plan, 7, NOW).queue.contains(&CARD));
    let mut only_a = plan_over(&[A]);
    only_a.order = studyfrog_core::plan::Order::Due;
    assert!(!build(&env, only_a, 8, NOW).queue.contains(&CARD));
}

#[test]
pub(super) fn the_calendar_shows_the_card_on_each_stacks_own_day_and_a_move_changes_one_stack_only()
{
    use studyfrog_service::review_plan::{move_reviews, plan_reviews};
    use studyfrog_service::session::open_vault;
    use studyfrog_service::timezone::{local_day_of, local_day_start};

    let env = two_stacks();
    let dir = env.dir.clone();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    let mem = |due: i64| StoredMem {
        state: MemState {
            stability: 10.0,
            difficulty: 5.0,
        },
        due: UnixMs(due),
        last_review: UnixMs(NOW.0 - DAY),
    };
    let (in_5_weeks, in_3_weeks) = (NOW.0 + 35 * DAY, NOW.0 + 21 * DAY);
    save_mem_state_in(&s.conn, (CARD, A), &mem(in_5_weeks)).unwrap();
    save_mem_state_in(&s.conn, (CARD, B), &mem(in_3_weeks)).unwrap();
    let today = local_day_of(NOW);
    let plan = plan_reviews(&s, (today, today + 60)).unwrap();
    let day_of = |stack: Uid| {
        plan.iter()
            .find(|e| e.stack == Some(stack) && e.items.contains(&CARD))
            .map(|e| e.day)
    };
    assert_eq!(day_of(A), Some(local_day_of(UnixMs(in_5_weeks))));
    assert_eq!(day_of(B), Some(local_day_of(UnixMs(in_3_weeks))));

    move_reviews(&s, (Some(B), &[CARD]), today + 40, NOW).unwrap();
    assert_eq!(
        load_mem_state_in(&s.conn, (CARD, B)).unwrap().unwrap().due,
        local_day_start(today + 40)
    );
    let a_due = load_mem_state_in(&s.conn, (CARD, A)).unwrap().unwrap().due;
    assert_eq!(a_due, UnixMs(in_5_weeks), "A did not move");
}
