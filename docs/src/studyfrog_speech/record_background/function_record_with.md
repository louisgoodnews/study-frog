# `record_with`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/record_background.rs:32`
- **Visibility:** `pub`

## Purpose

Records from the source `open` makes until `stop` fires, then writes or discards the recording.
`open` gets the sender for mono blocks and returns a guard (kept alive while recording) and the sample rate.
Used by `record_in_background` with the microphone; tests pass a fake source.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
