//! The `achievements` entries of the key registry (STORY-0319). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `achievements` area: the filter tabs, their explanation and the empty list.
pub const ACHIEVEMENTS: &[KeyEntry] = &[
    entry(
        "achievements-checking",
        "Checking achievements…",
        "achievements",
    ),
    entry(
        "achievements-empty",
        "No achievements match this filter.",
        "achievements",
    ),
    entry("achievements-filter-all", "All", "achievements"),
    entry(
        "achievements-filter-all-hint",
        "Shows every achievement.",
        "achievements",
    ),
    entry("achievements-filter-vault", "Vault-wide", "achievements"),
    entry(
        "achievements-filter-vault-hint",
        "Shows the achievements of the vault as a whole.",
        "achievements",
    ),
    entry(
        "achievements-filter-stack-hint",
        "Shows the achievements of { $stack }.",
        "achievements",
    ),
    entry(
        "achievements-filter-explain",
        "All shows every achievement. Vault-wide shows those outside any stack. A stack tab shows that stack's achievements.",
        "achievements",
    ),
];
