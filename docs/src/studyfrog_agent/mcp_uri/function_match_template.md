# `match_template`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/mcp_uri.rs:6`
- **Visibility:** `pub`

## Purpose

The parts of `uri` that match the `{name}` parts of `template`, as (name, value), or `None` when
it does not match. A part is not empty and does not contain `/`. A template without parts
matches only itself.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
