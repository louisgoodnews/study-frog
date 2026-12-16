//! The types of the run setup form: the presets, the edits, and the fields as the user edits them.

use studyfrog_core::plan::{ItemKind, Order, ScheduleEffect, StateFilter};
use studyfrog_core::run::RunMode;
use studyfrog_core::uid::Uid;

/// A one-click starting point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Spaced repetition: what is due, plus new items.
    Spaced,
    /// Every item once, in library order.
    EverythingInOrder,
    /// Every item once, shuffled.
    Shuffled,
    /// The hardest items first.
    Hardest,
    /// What has not been seen for the longest time.
    Stalest,
}

/// One change to the form.
#[derive(Debug, Clone, PartialEq)]
pub enum SetupEdit {
    /// Reset every field to a preset.
    Preset(Preset),
    /// Flip cards or type answers.
    Mode(RunMode),
    /// How the queue is ordered.
    Order(Order),
    /// Whether ratings change the schedule.
    Effect(ScheduleEffect),
    /// Repeat items rated Again.
    Requeue(bool),
    /// Put the chosen items in a random order.
    Shuffle(bool),
    /// Maximum number of items (empty: no limit).
    Limit(String),
    /// Include or exclude a kind.
    Kind(ItemKind, bool),
    /// Include or exclude a stack.
    Stack(Uid, bool),
    /// Include or exclude several stacks at once (a stack and the stacks inside it).
    Stacks(Vec<Uid>, bool),
    /// Comma-separated tags (any of).
    Tags(String),
    /// Learning-state filter.
    State(StateFilter),
    /// Turn the difficulty filter on or off.
    DifficultyOn(bool),
    /// Lowest difficulty (1 to 10).
    DiffMin(String),
    /// Highest difficulty (1 to 10).
    DiffMax(String),
    /// Turn the familiarity filter on or off.
    FamOn(bool),
    /// Only items less familiar than this many percent.
    FamBelow(String),
    /// Change the pacing.
    Pacing(crate::setup_pacing::PacingEdit),
    /// Random sampling percentage for typed answers in answer mode (1..=100; None = 100%).
    TypedSample(Option<u8>),
    /// Run only the items that have cloze gaps (STORY-0259).
    ClozeOnly(bool),
}

/// The fields as the user edits them (text stays text until it is validated).
#[derive(Debug, Clone, PartialEq)]
pub struct SetupForm {
    /// Presentation mode.
    pub mode: RunMode,
    /// Queue order.
    pub order: Order,
    /// Effect on the schedule.
    pub effect: ScheduleEffect,
    /// Repeat items rated Again.
    pub requeue_again: bool,
    /// Shuffle the chosen items.
    pub shuffle: bool,
    /// Limit as typed.
    pub limit: String,
    /// Accepted kinds (empty: all).
    pub kinds: Vec<ItemKind>,
    /// Accepted stacks (empty: all).
    pub stacks: Vec<Uid>,
    /// Tags as typed, comma separated.
    pub tags: String,
    /// Learning state.
    pub state: StateFilter,
    /// Difficulty filter switched on.
    pub difficulty_on: bool,
    /// Lowest difficulty as typed.
    pub diff_min: String,
    /// Highest difficulty as typed.
    pub diff_max: String,
    /// Familiarity filter switched on.
    pub fam_on: bool,
    /// The familiarity bound as typed, in percent.
    pub fam_below: String,
    /// How the clock figures in the run.
    pub pacing: crate::setup_pacing::PacingForm,
    /// Random sampling percentage for typed answers (1..=100; None = 100%).
    pub typed_sample: Option<u8>,
    /// Only items with cloze gaps (STORY-0259).
    pub cloze_only: bool,
}
