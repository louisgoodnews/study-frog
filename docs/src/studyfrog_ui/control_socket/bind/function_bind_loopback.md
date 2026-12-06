# `bind_loopback`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_socket/bind.rs:60`
- **Visibility:** `pub`

## Purpose

Bind a loopback TCP listener on an ephemeral port with a new token. Compiled on every platform so the token
protocol is tested everywhere; Windows uses it as the control listener.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
