//! The standard scales of the learner's condition during a session: effort, focus, energy and difficulty.

use super::StandardScaleInfo;

/// The standard scale for how much mental exertion the session took.
pub(super) const EFFORT: StandardScaleInfo = StandardScaleInfo {
    id: "effort",
    name_key: "diary-scale-effort-name",
    question_key: "diary-scale-effort-question",
    level_keys: [
        (
            "diary-scale-effort-level-1-label",
            "diary-scale-effort-level-1-desc",
        ),
        (
            "diary-scale-effort-level-2-label",
            "diary-scale-effort-level-2-desc",
        ),
        (
            "diary-scale-effort-level-3-label",
            "diary-scale-effort-level-3-desc",
        ),
        (
            "diary-scale-effort-level-4-label",
            "diary-scale-effort-level-4-desc",
        ),
        (
            "diary-scale-effort-level-5-label",
            "diary-scale-effort-level-5-desc",
        ),
    ],
};

/// The standard scale for how well the learner kept concentration and resisted distractions.
pub(super) const FOCUS: StandardScaleInfo = StandardScaleInfo {
    id: "focus",
    name_key: "diary-scale-focus-name",
    question_key: "diary-scale-focus-question",
    level_keys: [
        (
            "diary-scale-focus-level-1-label",
            "diary-scale-focus-level-1-desc",
        ),
        (
            "diary-scale-focus-level-2-label",
            "diary-scale-focus-level-2-desc",
        ),
        (
            "diary-scale-focus-level-3-label",
            "diary-scale-focus-level-3-desc",
        ),
        (
            "diary-scale-focus-level-4-label",
            "diary-scale-focus-level-4-desc",
        ),
        (
            "diary-scale-focus-level-5-label",
            "diary-scale-focus-level-5-desc",
        ),
    ],
};

/// The standard scale for the learner's energy and vitality during the session.
pub(super) const ENERGY: StandardScaleInfo = StandardScaleInfo {
    id: "energy",
    name_key: "diary-scale-energy-name",
    question_key: "diary-scale-energy-question",
    level_keys: [
        (
            "diary-scale-energy-level-1-label",
            "diary-scale-energy-level-1-desc",
        ),
        (
            "diary-scale-energy-level-2-label",
            "diary-scale-energy-level-2-desc",
        ),
        (
            "diary-scale-energy-level-3-label",
            "diary-scale-energy-level-3-desc",
        ),
        (
            "diary-scale-energy-level-4-label",
            "diary-scale-energy-level-4-desc",
        ),
        (
            "diary-scale-energy-level-5-label",
            "diary-scale-energy-level-5-desc",
        ),
    ],
};

/// The standard scale for how challenging the session content felt.
pub(super) const DIFFICULTY: StandardScaleInfo = StandardScaleInfo {
    id: "difficulty",
    name_key: "diary-scale-difficulty-name",
    question_key: "diary-scale-difficulty-question",
    level_keys: [
        (
            "diary-scale-difficulty-level-1-label",
            "diary-scale-difficulty-level-1-desc",
        ),
        (
            "diary-scale-difficulty-level-2-label",
            "diary-scale-difficulty-level-2-desc",
        ),
        (
            "diary-scale-difficulty-level-3-label",
            "diary-scale-difficulty-level-3-desc",
        ),
        (
            "diary-scale-difficulty-level-4-label",
            "diary-scale-difficulty-level-4-desc",
        ),
        (
            "diary-scale-difficulty-level-5-label",
            "diary-scale-difficulty-level-5-desc",
        ),
    ],
};
