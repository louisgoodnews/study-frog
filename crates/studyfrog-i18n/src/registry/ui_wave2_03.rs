//! Wave 2 key registry entries, part 3: diary scales (focus, energy).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 3.
pub const ENTRIES: &[KeyEntry] = &[
    entry("diary-scale-focus-name", "Focus & Attention", "ui-diary"),
    entry(
        "diary-scale-focus-question",
        "How well did you maintain concentration and resist distractions?",
        "ui-diary",
    ),
    entry(
        "diary-scale-focus-level-1-label",
        "Highly distracted",
        "ui-diary",
    ),
    entry(
        "diary-scale-focus-level-1-desc",
        "Constant interruptions, daydreaming, or multitasking.",
        "ui-diary",
    ),
    entry("diary-scale-focus-level-2-label", "Wandering", "ui-diary"),
    entry(
        "diary-scale-focus-level-2-desc",
        "Frequent lapses in focus; difficult to stay on track.",
        "ui-diary",
    ),
    entry(
        "diary-scale-focus-level-3-label",
        "Moderate focus",
        "ui-diary",
    ),
    entry(
        "diary-scale-focus-level-3-desc",
        "Mostly on task with periodic brief distractions.",
        "ui-diary",
    ),
    entry("diary-scale-focus-level-4-label", "Sharp focus", "ui-diary"),
    entry(
        "diary-scale-focus-level-4-desc",
        "Sustained attention; easily ignored minor distractions.",
        "ui-diary",
    ),
    entry(
        "diary-scale-focus-level-5-label",
        "Deep immersion",
        "ui-diary",
    ),
    entry(
        "diary-scale-focus-level-5-desc",
        "Total immersion / flow state; completely undivided attention.",
        "ui-diary",
    ),
    entry("diary-scale-energy-name", "Energy level", "ui-diary"),
    entry(
        "diary-scale-energy-question",
        "What was your energy and vitality level during the session?",
        "ui-diary",
    ),
    entry("diary-scale-energy-level-1-label", "Drained", "ui-diary"),
    entry(
        "diary-scale-energy-level-1-desc",
        "Exhausted and fatigued; struggling to stay awake.",
        "ui-diary",
    ),
    entry("diary-scale-energy-level-2-label", "Low", "ui-diary"),
    entry(
        "diary-scale-energy-level-2-desc",
        "Sluggish and lethargic; low physical/mental stamina.",
        "ui-diary",
    ),
    entry("diary-scale-energy-level-3-label", "Steady", "ui-diary"),
    entry(
        "diary-scale-energy-level-3-desc",
        "Normal baseline energy; sufficient to study comfortably.",
        "ui-diary",
    ),
    entry("diary-scale-energy-level-4-label", "Energetic", "ui-diary"),
    entry(
        "diary-scale-energy-level-4-desc",
        "Lively and alert; active mental presence.",
        "ui-diary",
    ),
    entry("diary-scale-energy-level-5-label", "Peaked", "ui-diary"),
    entry(
        "diary-scale-energy-level-5-desc",
        "High vigor and peak alertness; brimming with vitality.",
        "ui-diary",
    ),
];
