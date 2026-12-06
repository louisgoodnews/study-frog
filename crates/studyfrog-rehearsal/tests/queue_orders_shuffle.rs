#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Queue shuffle: a seed reproduces the same order, while another seed or no shuffle gives a different one.

mod common;

use std::collections::HashMap;

use common::queue_gen::{NOW, Owned, borrow};
use studyfrog_core::plan::{Order, RunPlan, plan_shuffled};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::queue::build::build_queue;
use studyfrog_rehearsal::queue::candidate::{Budget, Budgets, budget_unlimited};
use studyfrog_srs::params::params_default;

fn plan(order: Order, seed: u64) -> RunPlan {
    RunPlan {
        order,
        seed,
        shuffle: false,
        ..plan_shuffled(seed)
    }
}

fn shuffled(order: Order, seed: u64) -> RunPlan {
    RunPlan {
        shuffle: true,
        ..plan(order, seed)
    }
}

fn queue(items: &[Owned], plan: &RunPlan, budget: Budget) -> Vec<Uid> {
    build_queue(
        &borrow(items),
        plan,
        NOW,
        &Budgets {
            global: budget,
            per_stack: HashMap::new(),
        },
        &params_default(),
    )
}

#[test]
fn shuffle_is_reproducible_and_seed_dependent() {
    let items: Vec<Owned> = (0..20)
        .map(|i| Owned {
            uid: i + 1,
            kind: studyfrog_core::plan::ItemKind::Card,
            stack: 1,
            tags: Vec::new(),
            position: i as u32,
            memory: None,
            due: None,
            last_review: None,
        })
        .collect();
    let a = queue(&items, &shuffled(Order::Sequential, 1), budget_unlimited());
    assert_eq!(
        a,
        queue(&items, &shuffled(Order::Sequential, 1), budget_unlimited())
    );
    assert_ne!(
        a,
        queue(&items, &shuffled(Order::Sequential, 2), budget_unlimited())
    );
    assert_ne!(
        a,
        queue(&items, &plan(Order::Sequential, 1), budget_unlimited())
    );
}
