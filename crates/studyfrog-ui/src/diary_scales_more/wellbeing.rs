//! The stress, motivation and restedness scales of `diary_scales_more` (see `docs/specs/diary.md`).

use crate::diary_scales::StandardScaleInfo;

/// Stress & Pressure scale.
pub const STRESS: StandardScaleInfo = StandardScaleInfo {
    id: "stress",
    name: "Stress & Pressure",
    question: "What degree of stress, pressure, or anxiety did you feel?",
    levels: [
        (
            "Completely serene",
            "Total peace and relaxation; zero tension.",
        ),
        (
            "Low stress",
            "Mild awareness of deadlines, but comfortably calm.",
        ),
        (
            "Moderate pressure",
            "Noticeable deadline or test pressure; manageable arousal.",
        ),
        (
            "High stress",
            "Pronounced anxiety or worry; uneasy tension.",
        ),
        ("Overwhelmed", "Acute anxiety or panic; paralyzing stress."),
    ],
};

/// Motivation scale.
pub const MOTIVATION: StandardScaleInfo = StandardScaleInfo {
    id: "motivation",
    name: "Motivation",
    question: "How strong was your drive and desire to study?",
    levels: [
        (
            "Resistant",
            "Severe procrastination; had to force every minute.",
        ),
        (
            "Reluctant",
            "Low inclination; studied purely out of obligation.",
        ),
        (
            "Willing",
            "Neutral willingness; ready to get the work done.",
        ),
        ("Motivated", "Keen interest and proactive engagement."),
        (
            "Passionate",
            "Intense drive and curiosity; eager to explore and learn.",
        ),
    ],
};

/// Restedness & Sleep scale.
pub const SLEEP: StandardScaleInfo = StandardScaleInfo {
    id: "sleep",
    name: "Restedness & Sleep",
    question: "How rested and refreshed did you feel from your prior sleep?",
    levels: [
        (
            "Severely sleep-deprived",
            "Barely slept or heavy insomnia; cognitive fog.",
        ),
        ("Poorly rested", "Fragmented or brief sleep; woke up tired."),
        (
            "Adequately rested",
            "Sufficient rest; functioning normally.",
        ),
        ("Well-rested", "Good night's sleep; alert and refreshed."),
        (
            "Fully rejuvenated",
            "Ideal, uninterrupted deep sleep; peak physical readiness.",
        ),
    ],
};
