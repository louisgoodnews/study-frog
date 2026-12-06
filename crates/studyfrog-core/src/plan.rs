//! Run plans: how a rehearsal queue is built and what a run does to the schedule.
//! Plain data; queue building lives in `studyfrog-rehearsal`. See `docs/specs/rehearsal-run.md`.

use crate::uid::Uid;

mod presets;

pub use presets::{
    MAX_REQUEUES, filter_all, plan_hardest, plan_sequential, plan_shuffled, plan_spaced,
    plan_stalest,
};

/// The studiable kinds (stacks are containers, not studied).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// A note (its title can be rehearsed).
    Note,
    /// A flashcard.
    Card,
    /// A free-text question.
    Question,
}

/// How the queue is sequenced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    /// Spaced repetition: most overdue first, then new items, within daily budgets.
    Due,
    /// Library order, every filtered item once.
    Sequential,
    /// Highest FSRS difficulty first.
    HardestFirst,
    /// Lowest FSRS difficulty first.
    EasiestFirst,
    /// Least recently reviewed first (never reviewed first of all).
    StalestFirst,
    /// Lowest predicted recall first.
    LowestRetrievability,
    /// Lowest familiarity first (items with no history first of all).
    LeastFamiliar,
}

/// Which learning state an item must be in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateFilter {
    /// No restriction.
    Any,
    /// Never reviewed.
    New,
    /// Reviewed at least once.
    Learned,
    /// Reviewed and due now.
    Due,
    /// Reviewed and not yet due.
    NotDue,
}

/// Inclusive FSRS difficulty range (difficulty runs from 1 to 10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DifficultyRange {
    /// Lowest accepted difficulty.
    pub min: f32,
    /// Highest accepted difficulty.
    pub max: f32,
}

/// Which items may enter the queue. An empty list means no restriction on that axis.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemFilter {
    /// Accepted kinds.
    pub kinds: Vec<ItemKind>,
    /// Accepted stacks.
    pub stacks: Vec<Uid>,
    /// Item must carry at least one of these tags (compared case-insensitively).
    pub tags_any: Vec<String>,
    /// Learning state.
    pub state: StateFilter,
    /// Difficulty range; items without an FSRS state are excluded when set.
    pub difficulty: Option<DifficultyRange>,
    /// Only items less familiar than this (0 to 1); items with no history always pass.
    pub familiarity_below: Option<f32>,
    /// Only items whose text has cloze gaps (`{{c1::...}}`); the run shows them as cloze cards.
    pub cloze_only: bool,
}

/// What a run does to the schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScheduleEffect {
    /// Ratings feed the scheduler and are written as reviews.
    UpdateSchedule,
    /// Events and latencies are recorded; the schedule is untouched.
    PracticeOnly,
}

/// Everything needed to build and run a queue.
#[derive(Debug, Clone, PartialEq)]
pub struct RunPlan {
    /// Sequencing.
    pub order: Order,
    /// Admission filter.
    pub filter: ItemFilter,
    /// Effect on the schedule.
    pub effect: ScheduleEffect,
    /// Put the chosen items in a random order (seeded, reproducible). Independent of the order: a
    /// spaced run can be shuffled too, and the shuffle never changes which items are chosen, except
    /// for a sequential run with a limit, where it picks a random sample.
    pub shuffle: bool,
    /// Seed for shuffling and random tie-breaks.
    pub seed: u64,
    /// Cap on the queue length.
    pub limit: Option<u32>,
    /// Rated-Again items return to the end of the queue.
    pub requeue_again: bool,
    /// How the clock figures in the run: free, a countdown or a count up.
    pub pacing: crate::pacing::Pacing,
    /// Sampling percentage for typed written recall (1..=100); `None` means 100%.
    pub typed_sample: Option<u8>,
}

pub use crate::plan_names::{
    effect_from_name, effect_name, item_kind_from_name, item_kind_name, order_from_name,
    order_name, state_filter_from_name, state_filter_name,
};
