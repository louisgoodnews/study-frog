# `append_events_numbered`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/runs/events.rs:45`
- **Visibility:** `pub`

## Purpose

Append events, numbering each from its run's stored log. The caller's `seq` is only an order
hint: a screen that counts on its own (after the vault was reopened, or after a recovery wrote a
`run_aborted`) can no longer repeat a number. Call inside the caller's transaction. Returns the
events as stored.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
