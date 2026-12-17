use super::*;

#[test]
pub(super) fn daily_new_limit_is_spent_per_day_and_not_by_practice_runs() {
    let mut env = env_with(Some("daily_new_limit = 2\n"));
    let first = build(&env, plan_spaced(), 100, NOW);
    assert_eq!(
        first.queue,
        [Uid(11), Uid(12)],
        "only 2 of the 3 new cards today"
    );
    let mut run = started(&env, first);
    drive(&mut env, &mut run, NOW, script(&[Good, Good]));

    let again = build(&env, plan_spaced(), 101, at_day(0));
    assert!(
        again.queue.is_empty(),
        "the allowance is spent and nothing is due yet"
    );

    let mut practice = started(&env, build(&env, plan_sequential(), 102, NOW));
    drive(&mut env, &mut practice, NOW, script(&[Good, Good, Good]));
    assert!(
        build(&env, plan_spaced(), 103, NOW).queue.is_empty(),
        "practice-only runs do not count"
    );

    assert_eq!(
        build(&env, plan_spaced(), 104, at_day(1)).queue,
        [Uid(13)],
        "a new day, the next new card"
    );
}

#[test]
pub(super) fn daily_review_limit_caps_due_reviews_per_day() {
    let mut env = env_with(Some("daily_review_limit = 1\n"));
    let mut run = started(&env, build(&env, plan_spaced(), 100, NOW));
    drive(&mut env, &mut run, NOW, script(&[Good, Good, Good]));

    let day9 = build(&env, plan_spaced(), 101, at_day(9));
    assert_eq!(day9.queue.len(), 1, "three are due, one review allowed");
    let mut run = started(&env, day9);
    drive(&mut env, &mut run, at_day(9), script(&[Good]));
    assert!(
        build(&env, plan_spaced(), 102, at_day(9)).queue.is_empty(),
        "today's review allowance is spent"
    );
    assert_eq!(
        build(&env, plan_spaced(), 103, at_day(10)).queue.len(),
        1,
        "tomorrow one more"
    );
}
