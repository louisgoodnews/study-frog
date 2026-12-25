//! Part 8 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 8 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-settings-fsrs-improvement-pct",
        "{ $pct } %",
        "ui-settings",
    ),
    entry("ui-settings-fsrs-rmse", "RMSE", "ui-settings"),
    entry(
        "ui-settings-fsrs-reviews",
        "Reviews evaluated",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-fitted",
        "strength { $strength }, half-stability { $s_half } days",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-too-few",
        "Too few reviews for a verdict yet ({ $scored } of { $min } counted). Familiarity is on with its default values.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-factor-helps",
        "On your own history, familiarity improves the predictions of recall. Best values found: { $fitted }.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-plain-better",
        "On your own history, plain FSRS predicts your recall better. You can switch familiarity off with familiarity_strength = 0 in studyfrog.toml, or use the best values found: { $fitted }. Nothing is changed for you.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-similar",
        "On your own history, familiarity makes no clear difference to the predictions.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-title",
        "Does familiarity help?",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-loading",
        "Checking your review history…",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-counts",
        "{ $scored } review(s) in { $histories } history(ies), one for each item in each stack that reviewed it.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-logloss",
        "Log loss on the tested part (lower is better): plain { $plain }, with familiarity { $with_fam }.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-workload-more",
        "With these values you would review about { $percent } % more than without familiarity.",
        "ui-settings",
    ),
    entry(
        "ui-settings-replay-workload-less",
        "With these values you would review about { $percent } % less than without familiarity.",
        "ui-settings",
    ),
    entry(
        "ui-settings-tab-hint",
        "Shows this group of settings.",
        "ui-settings",
    ),
];
