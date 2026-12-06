# `fetch_speech_offer`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/speech_fetch.rs:12`
- **Visibility:** `pub`

## Purpose

Fetches `offer` into `models_dir/<its folder>` when `confirmed` is true. Nothing is contacted when it is false.
For an archive offer the archive is unpacked there after its digest is checked.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
