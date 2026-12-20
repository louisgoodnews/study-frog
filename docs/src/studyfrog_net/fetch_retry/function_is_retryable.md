# `is_retryable`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/fetch_retry.rs:55`
- **Visibility:** `pub`

## Purpose

Whether a failed try `try_no` (from 1) is worth another try. A digest mismatch gets one retry only, because each
retry downloads the whole file again.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
