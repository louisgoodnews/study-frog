//! The owner's difficulty stands in for memory: difficult before easy before unlabelled, and reversible.

use studyfrog_core::event::Difficulty;
use studyfrog_core::plan::{Order, plan_hardest};
use studyfrog_core::priority::Priority;
use studyfrog_rehearsal::queue::build::build_queue;
use studyfrog_rehearsal::queue::candidate::{Budgets, budget_unlimited, budgets_unlimited};
use studyfrog_srs::params::params_default;

use super::{NOW, ids, item};

#[test]
fn the_owners_difficulty_stands_in_for_the_memory_of_unreviewed_items() {
    let mut hard = item(1, Priority::Medium, None);
    hard.difficulty_hint = Some(Difficulty::Difficult);
    let mut easy = item(2, Priority::Medium, None);
    easy.difficulty_hint = Some(Difficulty::Easy);
    let plain = item(3, Priority::Medium, None);
    let items = [easy, plain, hard];
    let q = build_queue(
        &items,
        &plan_hardest(),
        NOW,
        &budgets_unlimited(),
        &params_default(),
    );
    assert_eq!(
        ids(&q),
        [1, 2, 3],
        "difficult, then easy, then the unlabelled"
    );
    let mut easiest = plan_hardest();
    easiest.order = Order::EasiestFirst;
    let q = build_queue(
        &items,
        &easiest,
        NOW,
        &Budgets {
            global: budget_unlimited(),
            per_stack: Default::default(),
        },
        &params_default(),
    );
    assert_eq!(ids(&q), [2, 1, 3]);
}
