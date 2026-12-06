# `parse_page_ranges`

- **Kind:** function
- **Crate:** `studyfrog_pdf`
- **Source:** `src/edit_ranges.rs:9`
- **Visibility:** `pub`

## Purpose

Ranges such as `1-3, 5` (pages counted from 1) as 0-based inclusive ranges; each must lie inside
`1..=page_count`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
