# `parse_sse_line`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/sidecar_client.rs:13`
- **Visibility:** `pub`

## Purpose

Extracts the payload from a single Server-Sent Events line.
Returns `Some(content)` if the line starts with `data:`, otherwise `None`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
