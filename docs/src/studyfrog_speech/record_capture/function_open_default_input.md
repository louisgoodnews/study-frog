# `open_default_input`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/record_capture.rs:14`
- **Visibility:** `pub`

## Purpose

Starts the default input device, sending mono `f32` blocks on `tx`. Returns the running stream and the
device's sample rate. Fails with `NoInputDevice` when the system has no microphone.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
