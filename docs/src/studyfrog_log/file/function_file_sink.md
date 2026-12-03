# `file_sink`

- **Kind:** function
- **Crate:** `studyfrog_log`
- **Source:** `src/file.rs:27`
- **Visibility:** `pub`

## Purpose

Creates a sink that appends each record as one line to `path`, creating parent folders.
Before a line would take the file past `max_bytes`, the file is rotated: `path` becomes
`path.1`, older copies move up to `path.<keep>`, and the oldest copy is dropped. A line is
always written to an empty file, even if it is longer than `max_bytes`.
Write errors are ignored, because a log must not stop the program.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
