//! The standard scales of how a session went: performance, goal success and confidence.

use super::StandardScaleInfo;

/// The standard scale for how well the learner performed overall in the session.
pub(super) const PERFORMANCE: StandardScaleInfo = StandardScaleInfo {
    id: "performance",
    name_key: "diary-scale-performance-name",
    question_key: "diary-scale-performance-question",
    level_keys: [
        (
            "diary-scale-performance-level-1-label",
            "diary-scale-performance-level-1-desc",
        ),
        (
            "diary-scale-performance-level-2-label",
            "diary-scale-performance-level-2-desc",
        ),
        (
            "diary-scale-performance-level-3-label",
            "diary-scale-performance-level-3-desc",
        ),
        (
            "diary-scale-performance-level-4-label",
            "diary-scale-performance-level-4-desc",
        ),
        (
            "diary-scale-performance-level-5-label",
            "diary-scale-performance-level-5-desc",
        ),
    ],
};

/// The standard scale for whether the session met the learner's study goal.
pub(super) const SUCCESS: StandardScaleInfo = StandardScaleInfo {
    id: "success",
    name_key: "diary-scale-success-name",
    question_key: "diary-scale-success-question",
    level_keys: [
        (
            "diary-scale-success-level-1-label",
            "diary-scale-success-level-1-desc",
        ),
        (
            "diary-scale-success-level-2-label",
            "diary-scale-success-level-2-desc",
        ),
        (
            "diary-scale-success-level-3-label",
            "diary-scale-success-level-3-desc",
        ),
        (
            "diary-scale-success-level-4-label",
            "diary-scale-success-level-4-desc",
        ),
        (
            "diary-scale-success-level-5-label",
            "diary-scale-success-level-5-desc",
        ),
    ],
};

/// The standard scale for how sure the learner is of the material.
pub(super) const CONFIDENCE: StandardScaleInfo = StandardScaleInfo {
    id: "confidence",
    name_key: "diary-scale-confidence-name",
    question_key: "diary-scale-confidence-question",
    level_keys: [
        (
            "diary-scale-confidence-level-1-label",
            "diary-scale-confidence-level-1-desc",
        ),
        (
            "diary-scale-confidence-level-2-label",
            "diary-scale-confidence-level-2-desc",
        ),
        (
            "diary-scale-confidence-level-3-label",
            "diary-scale-confidence-level-3-desc",
        ),
        (
            "diary-scale-confidence-level-4-label",
            "diary-scale-confidence-level-4-desc",
        ),
        (
            "diary-scale-confidence-level-5-label",
            "diary-scale-confidence-level-5-desc",
        ),
    ],
};
