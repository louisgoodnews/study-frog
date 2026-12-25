//! Wave 2 key registry entries, part 4: diary scales (understanding, mood).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 4.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "diary-scale-understanding-name",
        "Conceptual understanding",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-question",
        "How deeply did you comprehend the underlying concepts?",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-1-label",
        "Surface rote",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-1-desc",
        "Pure surface memorization without grasping the underlying logic.",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-2-label",
        "Vague grasp",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-2-desc",
        "Foggy comprehension; can recognize patterns but cannot explain why.",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-3-label",
        "Working understanding",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-3-desc",
        "Understand the main mechanisms and standard cases.",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-4-label",
        "Thorough comprehension",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-4-desc",
        "Clear understanding of concepts and their relations.",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-5-label",
        "Deep insight",
        "ui-diary",
    ),
    entry(
        "diary-scale-understanding-level-5-desc",
        "Comprehensive mastery; can explain, synthesize, and transfer easily.",
        "ui-diary",
    ),
    entry("diary-scale-mood-name", "Mood", "ui-diary"),
    entry(
        "diary-scale-mood-question",
        "What was your emotional disposition while studying?",
        "ui-diary",
    ),
    entry(
        "diary-scale-mood-level-1-label",
        "Frustrated / Negative",
        "ui-diary",
    ),
    entry(
        "diary-scale-mood-level-1-desc",
        "Irritable, bored, or resentful toward studying.",
        "ui-diary",
    ),
    entry("diary-scale-mood-level-2-label", "Subdued", "ui-diary"),
    entry(
        "diary-scale-mood-level-2-desc",
        "Unenthusiastic or flat; treating study as a chore.",
        "ui-diary",
    ),
    entry("diary-scale-mood-level-3-label", "Neutral", "ui-diary"),
    entry(
        "diary-scale-mood-level-3-desc",
        "Calm and even-keeled; steady emotional baseline.",
        "ui-diary",
    ),
    entry("diary-scale-mood-level-4-label", "Positive", "ui-diary"),
    entry(
        "diary-scale-mood-level-4-desc",
        "Cheerful and receptive; enjoying the process.",
        "ui-diary",
    ),
    entry(
        "diary-scale-mood-level-5-label",
        "Joyful / Inspired",
        "ui-diary",
    ),
    entry(
        "diary-scale-mood-level-5-desc",
        "Enthusiastic, curious, and excited by learning.",
        "ui-diary",
    ),
];
