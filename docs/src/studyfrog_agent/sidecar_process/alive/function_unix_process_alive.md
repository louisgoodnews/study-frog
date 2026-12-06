# `unix_process_alive`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_process/alive.rs:35`
- **Visibility:** private

## Purpose

Unix: `/proc` where it exists (checking the zombie state), else `kill -0`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
