//! Wave 2 key registry entries, part 12: diary scales (difficulty, satisfaction).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 12.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "diary-scale-difficulty-name",
        "Perceived difficulty",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-question",
        "How challenging did the session content feel?",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-level-1-label",
        "Very easy",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-level-1-desc",
        "Trivial; basic recall requiring no problem-solving.",
        "ui-diary",
    ),
    entry("diary-scale-difficulty-level-2-label", "Easy", "ui-diary"),
    entry(
        "diary-scale-difficulty-level-2-desc",
        "Straightforward; comfortable material with few obstacles.",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-level-3-label",
        "Moderate",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-level-3-desc",
        "Balanced; appropriate level of challenge and friction.",
        "ui-diary",
    ),
    entry("diary-scale-difficulty-level-4-label", "Hard", "ui-diary"),
    entry(
        "diary-scale-difficulty-level-4-desc",
        "Demanding; complex concepts requiring deliberate analysis.",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-level-5-label",
        "Very hard",
        "ui-diary",
    ),
    entry(
        "diary-scale-difficulty-level-5-desc",
        "Extremely difficult; conceptually dense or unfamiliar obstacles.",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-name",
        "Satisfaction & Retention",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-question",
        "How satisfied are you with your session and how well it will stick?",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-1-label",
        "Disappointed",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-1-desc",
        "Frustrated; feeling that time was largely wasted.",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-2-label",
        "Unsatisfied",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-2-desc",
        "Discontented; doubt that the material will stick.",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-3-label",
        "Content",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-3-desc",
        "Reasonable progress; adequately satisfied with the outcome.",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-4-label",
        "Satisfied",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-4-desc",
        "Solid accomplishment; confident the knowledge will stick.",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-5-label",
        "Delighted",
        "ui-diary",
    ),
    entry(
        "diary-scale-satisfaction-level-5-desc",
        "Thrilled with progress; deep sense of fulfillment and durable memory.",
        "ui-diary",
    ),
];
