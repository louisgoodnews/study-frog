//! Non-punitive StudyFrog companion mood and cosmetic unlock catalog (`EPIC-081`, `SG-RISK-01`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks) and P8 (local-first, zero `EPIC-078` dependency).

mod catalog;

pub use catalog::COSMETIC_CATALOG;

/// Calm, non-punitive mood of the StudyFrog companion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanionMood {
    /// Newly unlocked achievement or milestone (`STORY-0255`).
    Milestone,
    /// Active streak or strong daily study care.
    Thriving,
    /// Studying today with steady engagement.
    Happy,
    /// Ready for a calm session.
    Focused,
    /// Idle days: resting calmly with zero guilt or health loss (`SG-RISK-01`).
    Resting,
}

/// Cosmetic slot on the vector companion frog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CosmeticSlot {
    /// Palette/body tint variant.
    Skin,
    /// Vector hat or prop drawn on the frog.
    Accessory,
}

/// One unlockable cosmetic item for the StudyFrog companion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosmeticItem {
    /// Stable identifier persisted in `app.toml`.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Cosmetic slot (`Skin` or `Accessory`).
    pub slot: CosmeticSlot,
    /// Built-in achievement rule ID that unlocks this item (`None` = unlocked by default).
    pub unlock_rule_id: Option<&'static str>,
    /// Short hint explaining how to unlock this item.
    pub unlock_hint: &'static str,
}

/// Evaluate the companion's non-punitive mood from recent study care.
///
/// Missed or idle days always resolve to [`CompanionMood::Resting`] with zero penalties.
pub fn evaluate_companion_mood(
    streak_days: u32,
    items_rated_today: u32,
    newly_unlocked: usize,
    days_since_last_review: Option<u32>,
) -> CompanionMood {
    if newly_unlocked > 0 {
        return CompanionMood::Milestone;
    }
    if days_since_last_review.is_some_and(|d| d >= 2) {
        return CompanionMood::Resting;
    }
    if streak_days >= 3 && items_rated_today > 0 {
        return CompanionMood::Thriving;
    }
    if items_rated_today > 0 {
        return CompanionMood::Happy;
    }
    if streak_days > 0 {
        return CompanionMood::Focused;
    }
    CompanionMood::Resting
}

/// Short label for a [`CompanionMood`].
pub fn companion_mood_label(mood: CompanionMood) -> &'static str {
    match mood {
        CompanionMood::Milestone => "Milestone",
        CompanionMood::Thriving => "Thriving",
        CompanionMood::Happy => "Happy",
        CompanionMood::Focused => "Focused",
        CompanionMood::Resting => "Resting",
    }
}

/// Calm, non-guilt-inducing status line for a [`CompanionMood`].
pub fn companion_mood_line(mood: CompanionMood) -> &'static str {
    match mood {
        CompanionMood::Milestone => "New milestone reached.",
        CompanionMood::Thriving => "In a steady study rhythm.",
        CompanionMood::Happy => "Energized from today's practice.",
        CompanionMood::Focused => "Ready when you are.",
        CompanionMood::Resting => "Resting calmly until your next session.",
    }
}

/// Return true when `id` is unlocked given the set of unlocked achievement rule IDs.
pub fn is_cosmetic_unlocked(id: &str, unlocked_rule_ids: &[&str]) -> bool {
    let Some(item) = COSMETIC_CATALOG.iter().find(|c| c.id == id) else {
        return false;
    };
    match item.unlock_rule_id {
        None => true,
        Some(rule) => unlocked_rule_ids.contains(&rule),
    }
}

/// Return all cosmetics unlocked by `unlocked_rule_ids`.
pub fn unlocked_cosmetics(unlocked_rule_ids: &[&str]) -> Vec<&'static CosmeticItem> {
    COSMETIC_CATALOG
        .iter()
        .filter(|c| is_cosmetic_unlocked(c.id, unlocked_rule_ids))
        .collect()
}

/// Find a cosmetic item linked to a newly unlocked achievement rule ID.
pub fn cosmetic_for_rule(rule_id: &str) -> Option<&'static CosmeticItem> {
    COSMETIC_CATALOG
        .iter()
        .find(|c| c.unlock_rule_id == Some(rule_id))
}
