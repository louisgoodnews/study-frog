# `serve_socket`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_stdio/socket.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Bind the control socket under the run folder, publish it for `vault`, and serve it. `None` when it
cannot be bound (the reason is printed to standard error).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
