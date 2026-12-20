# `expire_due`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/trash_expiry.rs:34`
- **Visibility:** `pub`

## Purpose

Deletes for good the entries of `root`'s trash that have been there 30 days by `now` (milliseconds
since the Unix epoch). Returns how many were deleted.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
