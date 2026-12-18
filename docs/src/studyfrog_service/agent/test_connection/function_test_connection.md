# `test_connection`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/agent/calls.rs:63`
- **Visibility:** `pub`

## Purpose

Check that a connection answers: one tiny request with no vault text in it, through the same
path as every question (the same consent rule for remote providers, the same log line). The
answer is a sentence for the user; the API key never appears in it, even when a server echoes it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
