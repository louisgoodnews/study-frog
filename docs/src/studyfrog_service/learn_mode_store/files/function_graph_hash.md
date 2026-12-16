# `graph_hash`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/learn_mode_store/files.rs:81`
- **Visibility:** `pub`

## Purpose

A stable 64-bit FNV-1a hash of a stored mode's text, as 16 hex digits. Unlike `DefaultHasher`, it does not
change between Rust releases, so a run's graph can be matched to its file later.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
