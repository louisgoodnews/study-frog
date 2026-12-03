# `shutdown_sidecar`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_supervisor.rs:132`
- **Visibility:** `pub`

## Purpose

Stop the sidecar process and transition status to `Stopped`.

Drops and reaps the child process handle, reclaiming memory.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
