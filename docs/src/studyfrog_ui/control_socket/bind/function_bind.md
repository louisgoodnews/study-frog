# `bind`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_socket/bind.rs:29`
- **Visibility:** `pub`

## Purpose

Bind the control listener in `run`. On Unix this creates the directory (only the user may enter it) and fails
when another instance answers on the socket. On Windows it binds a loopback port.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
