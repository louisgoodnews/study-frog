# `save`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/scripting/jobs/file.rs:21`
- **Visibility:** `pub`

## Purpose

Write the jobs to `scripts.toml`, but only when the text reads back with no errors (the file is replaced
whole, through a temporary file, so a failed write leaves the old one).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
