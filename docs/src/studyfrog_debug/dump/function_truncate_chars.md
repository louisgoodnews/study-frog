# `truncate_chars`

- **Kind:** function
- **Crate:** `studyfrog_debug`
- **Source:** `src/dump.rs:21`
- **Visibility:** `pub`

## Purpose

Returns `text` unchanged if it has at most `max` characters. Otherwise returns its first
`max - 1` characters followed by an ellipsis, so the result has exactly `max` characters.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
