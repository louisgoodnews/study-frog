# `record_in_background`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/record_background.rs:18`
- **Visibility:** `pub`

## Purpose

Starts a recording to `path` and returns at once. It runs until a message arrives on `stop` or `stop` is dropped
(the release). The result is sent on `results`; a dropped receiver means nobody waits, so the send is ignored.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
