# `normalise_blank`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/prompt_normalise.rs:9`
- **Visibility:** `pub`

## Purpose

The text with its layout made valid. Line endings become `\n`; blank lines at the start and end are removed, and a
run of blank lines outside a code block becomes one; a code fence still open at the end is closed. A non-empty
result ends with one newline; the empty text stays empty.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
