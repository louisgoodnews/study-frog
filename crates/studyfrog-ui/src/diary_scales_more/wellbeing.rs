//! The stress, motivation and restedness scales of `diary_scales_more` (see `docs/specs/diary.md`).

use crate::diary_scales::StandardScaleInfo;

/// Stress & Pressure scale.
pub const STRESS: StandardScaleInfo = StandardScaleInfo {
    id: "stress",
    name_key: "diary-scale-stress-name",
    question_key: "diary-scale-stress-question",
    level_keys: [
        (
            "diary-scale-stress-level-1-label",
            "diary-scale-stress-level-1-desc",
        ),
        (
            "diary-scale-stress-level-2-label",
            "diary-scale-stress-level-2-desc",
        ),
        (
            "diary-scale-stress-level-3-label",
            "diary-scale-stress-level-3-desc",
        ),
        (
            "diary-scale-stress-level-4-label",
            "diary-scale-stress-level-4-desc",
        ),
        (
            "diary-scale-stress-level-5-label",
            "diary-scale-stress-level-5-desc",
        ),
    ],
};

/// Motivation scale.
pub const MOTIVATION: StandardScaleInfo = StandardScaleInfo {
    id: "motivation",
    name_key: "diary-scale-motivation-name",
    question_key: "diary-scale-motivation-question",
    level_keys: [
        (
            "diary-scale-motivation-level-1-label",
            "diary-scale-motivation-level-1-desc",
        ),
        (
            "diary-scale-motivation-level-2-label",
            "diary-scale-motivation-level-2-desc",
        ),
        (
            "diary-scale-motivation-level-3-label",
            "diary-scale-motivation-level-3-desc",
        ),
        (
            "diary-scale-motivation-level-4-label",
            "diary-scale-motivation-level-4-desc",
        ),
        (
            "diary-scale-motivation-level-5-label",
            "diary-scale-motivation-level-5-desc",
        ),
    ],
};

/// Restedness & Sleep scale.
pub const SLEEP: StandardScaleInfo = StandardScaleInfo {
    id: "sleep",
    name_key: "diary-scale-sleep-name",
    question_key: "diary-scale-sleep-question",
    level_keys: [
        (
            "diary-scale-sleep-level-1-label",
            "diary-scale-sleep-level-1-desc",
        ),
        (
            "diary-scale-sleep-level-2-label",
            "diary-scale-sleep-level-2-desc",
        ),
        (
            "diary-scale-sleep-level-3-label",
            "diary-scale-sleep-level-3-desc",
        ),
        (
            "diary-scale-sleep-level-4-label",
            "diary-scale-sleep-level-4-desc",
        ),
        (
            "diary-scale-sleep-level-5-label",
            "diary-scale-sleep-level-5-desc",
        ),
    ],
};
