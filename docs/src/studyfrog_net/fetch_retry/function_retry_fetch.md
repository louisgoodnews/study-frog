# `retry_fetch`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/fetch_retry.rs:24`
- **Visibility:** `pub`

## Purpose

Runs `op` with its try number (from 1) until it succeeds, the policy's tries are spent, or `retryable` says the failure
cannot pass. `pause` is given each wait (the caller injects it: [`wait`] in production, a recorder in tests). On failure
returns the last error, with the number of tries when there was more than one.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
