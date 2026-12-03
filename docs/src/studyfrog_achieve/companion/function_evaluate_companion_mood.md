# `evaluate_companion_mood`

- **Kind:** function
- **Crate:** `studyfrog_achieve`
- **Source:** `src/companion.rs:93`
- **Visibility:** `pub`

## Purpose

Evaluate the companion's non-punitive mood from recent study care.

Missed or idle days always resolve to [`CompanionMood::Resting`] with zero penalties.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
