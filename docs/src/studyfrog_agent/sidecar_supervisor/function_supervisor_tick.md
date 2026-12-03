# `supervisor_tick`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_supervisor.rs:160`
- **Visibility:** `pub`

## Purpose

Periodic supervisor tick routine.

1. Inspects the health of the child process if running (transitions to `Failed` if exited).
2. Checks idle timeout and triggers auto-shutdown to reclaim memory if expired.

Returns `true` if an idle shutdown was executed on this tick.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
