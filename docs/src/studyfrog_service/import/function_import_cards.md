# `import_cards`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/import.rs:33`
- **Visibility:** `pub`

## Purpose

Write every card into the stack at `folder`, then reindex once. A card that cannot be written
(an empty side, an unusable title) is skipped and reported; the others are kept.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
