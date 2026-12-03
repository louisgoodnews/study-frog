# `parse_request`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_parse.rs:92`
- **Visibility:** `pub`

## Purpose

Read one request line. The id is `null` for a line of words or JSON without one; a bad line
keeps the id it had, so its error can be matched to it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
