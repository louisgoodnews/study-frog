# `read_aloud_fault`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/read_language.rs:32`
- **Visibility:** `pub`

## Purpose

The fault disabling the read-aloud control for an item, or `None` when it can be used. The language is checked
first: a German or unset item gets `speech-read-english-only` whether or not the voice is installed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
