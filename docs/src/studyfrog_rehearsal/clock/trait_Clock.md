# `Clock`

- **Kind:** trait
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/clock.rs:10`
- **Visibility:** `pub`

## Purpose

Source of monotonic milliseconds since the run began. The one place a trait is warranted here:
production uses the system clock, tests use a manual one.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
