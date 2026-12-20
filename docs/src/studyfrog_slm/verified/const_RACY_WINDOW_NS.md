# `RACY_WINDOW_NS`

- **Kind:** const
- **Crate:** `studyfrog_slm`
- **Source:** `src/verified.rs:9`
- **Visibility:** `pub`

## Purpose

How long after a file's change time a check is still racy, in nanoseconds. A change inside the clock's
granularity may leave the change time as it was, so a check that ran this close to it is not trusted (DEC-0103).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
