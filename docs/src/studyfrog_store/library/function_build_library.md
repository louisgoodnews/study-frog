# `build_library`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/library.rs:111`
- **Visibility:** `pub`

## Purpose

Build the library: stacks first, then every note, card and question in path order.
Files that failed to parse are left out (they are reported by the scan).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
