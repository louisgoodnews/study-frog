# `check_consent`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_model.rs:17`
- **Visibility:** `pub`

## Purpose

Refuses before anything is sent when `provider` is remote and the user has not allowed vault text
to go to it. Local providers are always allowed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
