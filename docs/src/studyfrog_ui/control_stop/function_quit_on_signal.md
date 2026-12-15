# `quit_on_signal`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_stop.rs:21`
- **Visibility:** `pub`

## Purpose

Sends `Job::Quit` to the engine when SIGINT or SIGTERM arrives, so the daemon ends its loop and
returns instead of being killed mid-write. Returns an error when the signal handlers cannot be set.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
