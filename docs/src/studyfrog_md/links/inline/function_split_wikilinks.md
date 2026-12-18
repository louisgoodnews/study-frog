# `split_wikilinks`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/links/inline.rs:22`
- **Visibility:** `pub`

## Purpose

Split inline text (a single run, no code) into plain text and wikilinks, in order. Escaped
`\[[` and malformed links stay plain text.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
