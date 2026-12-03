# `stack_folders`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/overview.rs:112`
- **Visibility:** `pub`

## Purpose

Each stack's uid and folder, without the item counts: what a lookup by folder needs. The counts of
[`load_overview`] scan the item table once per stack, so a per-rating lookup must not use them.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
