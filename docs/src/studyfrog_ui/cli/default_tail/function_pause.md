# `pause`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/cli.rs:88`
- **Visibility:** `pub(crate)`

## Purpose

Wait before looking at the log again. The one place this command blocks: it is a command-line
edge, not domain code, so it is passed to `follow` rather than called inside it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
