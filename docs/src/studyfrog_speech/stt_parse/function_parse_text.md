# `parse_text`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/stt_parse.rs:8`
- **Visibility:** `pub`

## Purpose

The transcript in the last JSON object of `stdout` that has a string `text` field, trimmed.
`None` when no such object is there, which the caller reports as a failed run.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
