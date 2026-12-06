//! The built-in run plans: the presets the run screen offers.

use super::{ItemFilter, Order, RunPlan, ScheduleEffect, StateFilter};

/// How often one item may be requeued within a run.
pub const MAX_REQUEUES: u8 = 3;

/// A filter that admits everything.
pub fn filter_all() -> ItemFilter {
    ItemFilter {
        kinds: Vec::new(),
        stacks: Vec::new(),
        tags_any: Vec::new(),
        state: StateFilter::Any,
        difficulty: None,
        familiarity_below: None,
        cloze_only: false,
    }
}

/// A plan with the given order, effect and requeue rule; every other field takes its default.
fn plan(order: Order, effect: ScheduleEffect, requeue_again: bool) -> RunPlan {
    RunPlan {
        order,
        filter: filter_all(),
        effect,
        shuffle: false,
        seed: 0,
        limit: None,
        requeue_again,
        pacing: crate::pacing::Pacing::Free,
        typed_sample: None,
    }
}

/// Spaced repetition: due-first, updates the schedule, lapses come back in the same run.
pub fn plan_spaced() -> RunPlan {
    plan(Order::Due, ScheduleEffect::UpdateSchedule, true)
}

/// Run through every item once in library order.
pub fn plan_sequential() -> RunPlan {
    plan(Order::Sequential, ScheduleEffect::PracticeOnly, false)
}

/// Run through every item once in a reproducible random order.
pub fn plan_shuffled(seed: u64) -> RunPlan {
    RunPlan {
        seed,
        shuffle: true,
        ..plan(Order::Sequential, ScheduleEffect::PracticeOnly, false)
    }
}

/// Drill the hardest items first.
pub fn plan_hardest() -> RunPlan {
    plan(Order::HardestFirst, ScheduleEffect::PracticeOnly, true)
}

/// Review what has not been seen for the longest time.
pub fn plan_stalest() -> RunPlan {
    plan(Order::StalestFirst, ScheduleEffect::PracticeOnly, false)
}
