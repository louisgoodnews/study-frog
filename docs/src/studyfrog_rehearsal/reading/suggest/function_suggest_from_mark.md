# `suggest_from_mark`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/reading/suggest.rs:70`
- **Visibility:** `pub`

## Purpose

The suggestion from the user's own mark: an item marked difficult but rated Good or Easy is
suggested Hard; an item marked easy and rated Good is suggested Easy. A medium mark, an unmarked
item and a low rating suggest nothing.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
