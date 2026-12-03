# `check_achievements`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/achievements.rs:99`
- **Visibility:** `pub`

## Purpose

Measure every achievement at `now` (`offset_minutes` is the local UTC offset), remember the ones
that unlocked, and report all of them. Safe to call as often as wanted: an unlock happens once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
