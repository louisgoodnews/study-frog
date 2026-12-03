# `with_request_retention`

- **Kind:** function
- **Crate:** `studyfrog_config`
- **Source:** `src/retention_edit.rs:35`
- **Visibility:** `pub`

## Purpose

The text with `request_retention = r` in the top level (`table` `None`, as in `_stack.toml`) or in the table
`table` (`Some("srs")`, as in `studyfrog.toml`): the line replaced when there is one, else added at the start of
the table (at the end of the top level), or a new table at the end of the file.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
