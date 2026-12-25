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
    /// Fluent key for the display name (e.g. "diary-scale-performance-name").
    pub name_key: &'static str,
    /// Fluent key for the explanatory question prompt.
    pub question_key: &'static str,
    /// Fluent keys `(label_key, desc_key)` for levels 1 to 5.
    pub level_keys: [(&'static str, &'static str); 5],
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

/// Retrieve the localized label and description for a given scale and 1-based level.
pub fn scale_level_label(id: &str, level: u8) -> Option<(String, String)> {
    if !(1..=5).contains(&level) {
        return None;
    }
    let info = standard_scale_info(id)?;
    let (label_key, desc_key) = info.level_keys[usize::from(level - 1)];
    Some((
        crate::view::help::tr(label_key),
        crate::view::help::tr(desc_key),
    ))
}

/// Descriptive tooltip for a scale button.
pub fn scale_level_tooltip(id: &str, level: u8) -> String {
    let lvl = level.to_string();
    scale_level_label(id, level).map_or_else(
        || crate::view::help::tr_args("diary-scale-level", &[("level", &lvl)]),
        |(label, desc)| {
            crate::view::help::tr_args(
                "diary-scale-level-tooltip",
                &[("level", &lvl), ("label", &label), ("desc", &desc)],
            )
        },
    )
}
