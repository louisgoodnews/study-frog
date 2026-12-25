//! Wave 2 key registry entries, part 13: diary scales (stress, motivation).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 13.
pub const ENTRIES: &[KeyEntry] = &[
    entry("diary-scale-stress-name", "Stress & Pressure", "ui-diary"),
    entry(
        "diary-scale-stress-question",
        "What degree of stress, pressure, or anxiety did you feel?",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-1-label",
        "Completely serene",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-1-desc",
        "Total peace and relaxation; zero tension.",
        "ui-diary",
    ),
    entry("diary-scale-stress-level-2-label", "Low stress", "ui-diary"),
    entry(
        "diary-scale-stress-level-2-desc",
        "Mild awareness of deadlines, but comfortably calm.",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-3-label",
        "Moderate pressure",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-3-desc",
        "Noticeable deadline or test pressure; manageable arousal.",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-4-label",
        "High stress",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-4-desc",
        "Pronounced anxiety or worry; uneasy tension.",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-5-label",
        "Overwhelmed",
        "ui-diary",
    ),
    entry(
        "diary-scale-stress-level-5-desc",
        "Acute anxiety or panic; paralyzing stress.",
        "ui-diary",
    ),
    entry("diary-scale-motivation-name", "Motivation", "ui-diary"),
    entry(
        "diary-scale-motivation-question",
        "How strong was your drive and desire to study?",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-1-label",
        "Resistant",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-1-desc",
        "Severe procrastination; had to force every minute.",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-2-label",
        "Reluctant",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-2-desc",
        "Low inclination; studied purely out of obligation.",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-3-label",
        "Willing",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-3-desc",
        "Neutral willingness; ready to get the work done.",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-4-label",
        "Motivated",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-4-desc",
        "Keen interest and proactive engagement.",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-5-label",
        "Passionate",
        "ui-diary",
    ),
    entry(
        "diary-scale-motivation-level-5-desc",
        "Intense drive and curiosity; eager to explore and learn.",
        "ui-diary",
    ),
];
