# `before_deadline`

- **Kind:** function
- **Crate:** `studyfrog_srs`
- **Source:** `src/familiarity.rs:72`
- **Visibility:** `pub`

## Purpose

The interval as chosen by familiarity, kept from running past a deadline: a longer interval than the base one is
cut back to the days left until an exam or due date, but never below the base interval itself.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
