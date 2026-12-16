# `fresh_id_source`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/create/ids.rs:21`
- **Visibility:** `pub`

## Purpose

An id source from the clock and the operating system's random bytes (`getrandom`: the system RNG on
every platform, `/dev/urandom` is not there on Windows).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
