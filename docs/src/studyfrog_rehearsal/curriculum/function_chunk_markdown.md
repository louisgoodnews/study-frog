# `chunk_markdown`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/curriculum.rs:24`
- **Visibility:** `pub`

## Purpose

Cut Markdown notes into chunks: one or more per heading, each at most [`MAX_CHUNK_CHARS`] long,
split at blank lines. Headings inside code fences are not headings.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
