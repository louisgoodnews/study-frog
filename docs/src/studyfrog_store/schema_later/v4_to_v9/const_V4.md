# `V4`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_later/v4_to_v9.rs:59`
- **Visibility:** `pub(crate)`

## Purpose

Authoritative planning data (ADR 0003): the calendar's sessions and the kanban board. Dates are
ISO `YYYY-MM-DD` text. Cards belong to a column and are ordered by `pos`; deleting a column
would delete its cards, so the service moves them away first.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
