# `read_aloud_reason`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/read_language.rs:22`
- **Visibility:** `pub`

## Purpose

The reason the read-aloud control is disabled for an item, or `None` when it can be used. The language is checked
first: a German or unset item gets the English-only message whether or not the voice is installed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
