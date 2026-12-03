# `follow`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_logs.rs:82`
- **Visibility:** `pub`

## Purpose

Send every entry written to `path` after its first `seen` bytes, until `alive` turns false or a write fails.
`wait` is the pause between looks at the file.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
