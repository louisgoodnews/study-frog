# `relocate`

- **Kind:** function
- **Crate:** `studyfrog_config`
- **Source:** `src/pdf_marks.rs:234`
- **Visibility:** `pub`

## Purpose

The page a mark is on now: its own page if the text it covers is still there, else the first page
that holds that text, else `None`. `pages` are the pages' plain texts.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
