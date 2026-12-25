//! Wave 2 key registry entries, part 2: diary scales (confidence, effort).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 2.
pub const ENTRIES: &[KeyEntry] = &[
    entry("diary-scale-confidence-name", "Confidence", "ui-diary"),
    entry(
        "diary-scale-confidence-question",
        "How certain and confident are you in your grasp of the material?",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-1-label",
        "Very doubtful",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-1-desc",
        "Constantly guessing; low belief in retention.",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-2-label",
        "Insecure",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-2-desc",
        "Unsteady grasp; frequent second-guessing.",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-3-label",
        "Moderately confident",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-3-desc",
        "Reasonable confidence in familiar areas, uncertain on edges.",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-4-label",
        "Confident",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-4-desc",
        "Solid assurance; sure of answers without hesitation.",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-5-label",
        "Fully confident",
        "ui-diary",
    ),
    entry(
        "diary-scale-confidence-level-5-desc",
        "Complete conviction; total trust in retention and mastery.",
        "ui-diary",
    ),
    entry("diary-scale-effort-name", "Mental effort", "ui-diary"),
    entry(
        "diary-scale-effort-question",
        "How much mental exertion was required?",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-1-label",
        "Minimal effort",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-1-desc",
        "Breezed through without active strain.",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-2-label",
        "Light effort",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-2-desc",
        "Modest concentration required; smooth pacing.",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-3-label",
        "Moderate effort",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-3-desc",
        "Balanced mental exertion; healthy working engagement.",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-4-label",
        "High effort",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-4-desc",
        "Intensive cognitive strain; sustained hard concentration.",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-5-label",
        "Exhausting effort",
        "ui-diary",
    ),
    entry(
        "diary-scale-effort-level-5-desc",
        "Maximum cognitive exertion; pushed mental capacity to the limit.",
        "ui-diary",
    ),
];
