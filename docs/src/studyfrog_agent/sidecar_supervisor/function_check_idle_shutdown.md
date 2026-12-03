# `check_idle_shutdown`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_supervisor.rs:142`
- **Visibility:** `pub`

## Purpose

Check if the idle timeout has expired, and if so, shut down the child process.

Returns `true` if an idle shutdown was triggered, `false` otherwise.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
