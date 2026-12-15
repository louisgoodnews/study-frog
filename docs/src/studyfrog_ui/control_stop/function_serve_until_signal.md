# `serve_until_signal`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_stop.rs:12`
- **Visibility:** `pub`

## Purpose

Announces the daemon and arranges for SIGINT or SIGTERM to end it. Without the handler the daemon still
runs until it is killed, so a failure to install it is reported rather than fatal.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
