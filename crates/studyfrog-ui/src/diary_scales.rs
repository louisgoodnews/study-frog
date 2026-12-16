//! Standard rating scales and exact wording for each scale level (1 to 5).
//! See Section 2 of `docs/specs/diary.md`.

use crate::diary_scales_more::{MOOD, MOTIVATION, SATISFACTION, SLEEP, STRESS, UNDERSTANDING};

mod condition;
mod outcome;

use condition::{DIFFICULTY, EFFORT, ENERGY, FOCUS};
use outcome::{CONFIDENCE, PERFORMANCE, SUCCESS};

/// Information about one standard self-assessment scale.
pub struct StandardScaleInfo {
    /// Scale key matching front-matter (e.g. "performance").
    pub id: &'static str,
    /// Display name (e.g. "Performance").
    pub name: &'static str,
    /// Explanatory question prompt.
    pub question: &'static str,
    /// Exact level wording (label, description) for levels 1 to 5.
    pub levels: [(&'static str, &'static str); 5],
}

/// The thirteen standard scales, in the order the diary lists them.
const SCALES: [StandardScaleInfo; 13] = [
    PERFORMANCE,
    SUCCESS,
    CONFIDENCE,
    EFFORT,
    FOCUS,
    ENERGY,
    DIFFICULTY,
    SATISFACTION,
    UNDERSTANDING,
    MOOD,
    STRESS,
    MOTIVATION,
    SLEEP,
];

/// Retrieve scale metadata and wording by ID.
pub fn standard_scale_info(id: &str) -> Option<&'static StandardScaleInfo> {
    SCALES.iter().find(|s| s.id == id)
}

/// All 13 standard scale specifications in order.
pub fn all_standard_scale_infos() -> &'static [StandardScaleInfo] {
    &SCALES
}

/// Retrieve the label and description for a given scale and 1-based level.
pub fn scale_level_label(id: &str, level: u8) -> Option<(&'static str, &'static str)> {
    if !(1..=5).contains(&level) {
        return None;
    }
    let info = standard_scale_info(id)?;
    Some(info.levels[usize::from(level - 1)])
}

/// Descriptive tooltip for a scale button.
pub fn scale_level_tooltip(id: &str, level: u8) -> String {
    scale_level_label(id, level).map_or_else(
        || format!("Level {level}"),
        |(label, desc)| format!("{level} – {label}: {desc}"),
    )
}
