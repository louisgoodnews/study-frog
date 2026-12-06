//! The built-in catalog of companion cosmetics, each linked to the achievement that unlocks it.

use super::{CosmeticItem, CosmeticSlot};

/// Built-in vector companion cosmetics mapped to mastery/milestone achievements.
pub const COSMETIC_CATALOG: &[CosmeticItem] = &[
    CosmeticItem {
        id: "classic-frog",
        name: "Classic Frog",
        slot: CosmeticSlot::Skin,
        unlock_rule_id: None,
        unlock_hint: "Available from the start.",
    },
    CosmeticItem {
        id: "sage-pond",
        name: "Sage Pond",
        slot: CosmeticSlot::Skin,
        unlock_rule_id: Some("streak-3"),
        unlock_hint: "Reach a 3-day study streak.",
    },
    CosmeticItem {
        id: "scholar-cap",
        name: "Scholar Cap",
        slot: CosmeticSlot::Accessory,
        unlock_rule_id: Some("runs-5"),
        unlock_hint: "Finish 5 rehearsal runs.",
    },
    CosmeticItem {
        id: "wizard-hat",
        name: "Wizard Hat",
        slot: CosmeticSlot::Accessory,
        unlock_rule_id: Some("mastered-10"),
        unlock_hint: "Master 10 items.",
    },
    CosmeticItem {
        id: "golden-crown",
        name: "Golden Crown",
        slot: CosmeticSlot::Accessory,
        unlock_rule_id: Some("streak-14"),
        unlock_hint: "Reach a 14-day study streak.",
    },
    CosmeticItem {
        id: "aurora-frog",
        name: "Aurora Tint",
        slot: CosmeticSlot::Skin,
        unlock_rule_id: Some("mastered-50"),
        unlock_hint: "Master 50 items.",
    },
];
