# `record_activity`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_supervisor/idle.rs:8`
- **Visibility:** `pub`

## Purpose

Record user or API activity at the given timestamp in seconds.

Updates `last_activity_secs` to prevent idle timeout from expiring.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
