//! Filters and the shuffle switch, stored with a run.

use super::helpers::db;
use super::helpers::run;
use studyfrog_core::plan::{Order, RunPlan, plan_shuffled, plan_spaced};
use studyfrog_core::uid::Uid;
use studyfrog_store::runs::{insert_run, load_run};

#[test]
fn the_full_filter_round_trips_in_order() {
    use studyfrog_core::plan::{DifficultyRange, ItemFilter, ItemKind, StateFilter};
    let conn = db();
    let filter = ItemFilter {
        kinds: vec![ItemKind::Card, ItemKind::Note],
        stacks: vec![Uid(3), Uid(1)],
        tags_any: vec!["Ünï".into(), "a,b".into(), "x\ty".into()],
        state: StateFilter::NotDue,
        difficulty: Some(DifficultyRange { min: 2.5, max: 7.5 }),
        familiarity_below: None,
        cloze_only: true,
    };
    let stored = run(
        1,
        RunPlan {
            filter,
            ..plan_spaced()
        },
    );
    insert_run(&conn, &stored).unwrap();
    assert_eq!(load_run(&conn, Uid(1)).unwrap(), Some(stored));
}

#[test]
fn the_shuffle_switch_is_stored_with_any_order() {
    let conn = db();
    for (n, (order, shuffle)) in [
        (Order::Due, true),
        (Order::Due, false),
        (Order::HardestFirst, true),
    ]
    .into_iter()
    .enumerate()
    {
        let plan = RunPlan {
            order,
            shuffle,
            ..plan_shuffled(3)
        };
        let stored = run(10 + n as u128, plan);
        insert_run(&conn, &stored).unwrap();
        assert_eq!(load_run(&conn, stored.uid).unwrap(), Some(stored));
    }
}
