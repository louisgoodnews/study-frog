# `remaining_idle_secs`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_supervisor/idle.rs:23`
- **Visibility:** `pub`

## Purpose

Number of seconds remaining until idle shutdown at `now_secs`.

Returns 0 if already expired or if idle timeout is disabled.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
