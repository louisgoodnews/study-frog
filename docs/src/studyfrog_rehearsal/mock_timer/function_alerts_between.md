# `alerts_between`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/mock_timer.rs:49`
- **Visibility:** `pub`

## Purpose

Alerts crossed between two elapsed times (`before` exclusive, `after` inclusive). Each threshold
is reported once, in order, so a long gap between two checks does not skip the expiry.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
