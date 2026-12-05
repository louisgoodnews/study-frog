# `encode_wav`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/record_wav.rs:12`
- **Visibility:** `pub`

## Purpose

Encodes `samples` as a mono 16-bit PCM WAV file at `rate` samples per second.
The header sizes are 32-bit, so a buffer of more than 4 GiB of data is cut to that limit (never reached here).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
