#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Companion mood and cosmetic unlock tests (`EPIC-081`).

use studyfrog_achieve::companion::{
    COSMETIC_CATALOG, CompanionMood, cosmetic_for_rule, evaluate_companion_mood,
    is_cosmetic_unlocked, unlocked_cosmetics,
};

#[test]
fn idle_days_enter_calm_resting_state_without_penalties() {
    assert_eq!(
        evaluate_companion_mood(5, 0, 0, Some(4)),
        CompanionMood::Resting
    );
    assert_eq!(
        evaluate_companion_mood(0, 0, 0, None),
        CompanionMood::Resting
    );
    assert_eq!(
        evaluate_companion_mood(3, 5, 0, Some(0)),
        CompanionMood::Thriving
    );
    assert_eq!(
        evaluate_companion_mood(1, 2, 1, Some(0)),
        CompanionMood::Milestone
    );
}

#[test]
fn cosmetic_catalog_unlocks_from_achievement_rules() {
    assert!(is_cosmetic_unlocked("classic-frog", &[]));
    assert!(!is_cosmetic_unlocked("sage-pond", &[]));
    assert!(is_cosmetic_unlocked("sage-pond", &["streak-3"]));
    assert_eq!(cosmetic_for_rule("runs-5").unwrap().id, "scholar-cap");
    let unlocked = unlocked_cosmetics(&["streak-3", "runs-5"]);
    assert_eq!(unlocked.len(), 3);
    assert!(COSMETIC_CATALOG.len() >= 5);
}
