# `local_midnight`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/timezone.rs:24`
- **Visibility:** private

## Purpose

The instant a local day begins, refining the offset twice so a day starting just after a clock
change is placed correctly. (A midnight that does not exist resolves to the first instant after
the gap; an ambiguous one to the earlier instant.)

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
