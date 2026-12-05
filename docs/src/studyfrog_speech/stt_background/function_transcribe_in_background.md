# `transcribe_in_background`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/stt_background.rs:15`
- **Visibility:** `pub`

## Purpose

Starts a transcription and returns at once. The result is sent on `results` when the recognizer has finished.
If the receiver is gone, the result is dropped: nothing is waiting for it, so the send error is ignored on purpose.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
