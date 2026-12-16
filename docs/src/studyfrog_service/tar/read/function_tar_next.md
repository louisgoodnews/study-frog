# `tar_next`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/tar/read.rs:35`
- **Visibility:** `pub`

## Purpose

Read the next header; `None` at the end of the archive. Entries that are not regular files are
an error (a backup never contains them).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
