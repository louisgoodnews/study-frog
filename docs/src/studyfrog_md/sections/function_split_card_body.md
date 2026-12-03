# `split_card_body`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/sections.rs:9`
- **Visibility:** `pub`

## Purpose

Split at the first line that is exactly `???` outside a code fence. The newline before the
separator is not part of the front; everything after the separator line is the back.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
