# `sections`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_markdown.rs:24`
- **Visibility:** `pub`

## Purpose

Split a body into its `## ` sections (heading, text below it) and the text before the first one.
Pure. A `## ` line inside a code fence is text, not a heading.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
