//! Wave 2 key registry entries, part 14: diary scale (sleep).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 14.
pub const ENTRIES: &[KeyEntry] = &[
    entry("diary-scale-sleep-name", "Restedness & Sleep", "ui-diary"),
    entry(
        "diary-scale-sleep-question",
        "How rested and refreshed did you feel from your prior sleep?",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-1-label",
        "Severely sleep-deprived",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-1-desc",
        "Barely slept or heavy insomnia; cognitive fog.",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-2-label",
        "Poorly rested",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-2-desc",
        "Fragmented or brief sleep; woke up tired.",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-3-label",
        "Adequately rested",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-3-desc",
        "Sufficient rest; functioning normally.",
        "ui-diary",
    ),
    entry("diary-scale-sleep-level-4-label", "Well-rested", "ui-diary"),
    entry(
        "diary-scale-sleep-level-4-desc",
        "Good night's sleep; alert and refreshed.",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-5-label",
        "Fully rejuvenated",
        "ui-diary",
    ),
    entry(
        "diary-scale-sleep-level-5-desc",
        "Ideal, uninterrupted deep sleep; peak physical readiness.",
        "ui-diary",
    ),
];
