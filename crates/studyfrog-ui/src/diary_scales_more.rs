//! Standard scale definitions 7 to 13 (see `docs/specs/diary.md`); stress, motivation and sleep are in `wellbeing`.

use crate::diary_scales::StandardScaleInfo;

/// Satisfaction & Retention scale.
pub const SATISFACTION: StandardScaleInfo = StandardScaleInfo {
    id: "satisfaction",
    name_key: "diary-scale-satisfaction-name",
    question_key: "diary-scale-satisfaction-question",
    level_keys: [
        (
            "diary-scale-satisfaction-level-1-label",
            "diary-scale-satisfaction-level-1-desc",
        ),
        (
            "diary-scale-satisfaction-level-2-label",
            "diary-scale-satisfaction-level-2-desc",
        ),
        (
            "diary-scale-satisfaction-level-3-label",
            "diary-scale-satisfaction-level-3-desc",
        ),
        (
            "diary-scale-satisfaction-level-4-label",
            "diary-scale-satisfaction-level-4-desc",
        ),
        (
            "diary-scale-satisfaction-level-5-label",
            "diary-scale-satisfaction-level-5-desc",
        ),
    ],
};

/// Conceptual understanding scale.
pub const UNDERSTANDING: StandardScaleInfo = StandardScaleInfo {
    id: "understanding",
    name_key: "diary-scale-understanding-name",
    question_key: "diary-scale-understanding-question",
    level_keys: [
        (
            "diary-scale-understanding-level-1-label",
            "diary-scale-understanding-level-1-desc",
        ),
        (
            "diary-scale-understanding-level-2-label",
            "diary-scale-understanding-level-2-desc",
        ),
        (
            "diary-scale-understanding-level-3-label",
            "diary-scale-understanding-level-3-desc",
        ),
        (
            "diary-scale-understanding-level-4-label",
            "diary-scale-understanding-level-4-desc",
        ),
        (
            "diary-scale-understanding-level-5-label",
            "diary-scale-understanding-level-5-desc",
        ),
    ],
};

/// Mood scale.
pub const MOOD: StandardScaleInfo = StandardScaleInfo {
    id: "mood",
    name_key: "diary-scale-mood-name",
    question_key: "diary-scale-mood-question",
    level_keys: [
        (
            "diary-scale-mood-level-1-label",
            "diary-scale-mood-level-1-desc",
        ),
        (
            "diary-scale-mood-level-2-label",
            "diary-scale-mood-level-2-desc",
        ),
        (
            "diary-scale-mood-level-3-label",
            "diary-scale-mood-level-3-desc",
        ),
        (
            "diary-scale-mood-level-4-label",
            "diary-scale-mood-level-4-desc",
        ),
        (
            "diary-scale-mood-level-5-label",
            "diary-scale-mood-level-5-desc",
        ),
    ],
};

mod wellbeing;
pub use wellbeing::{MOTIVATION, SLEEP, STRESS};
