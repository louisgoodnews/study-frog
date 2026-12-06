# `windows_process_listed`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_process/alive.rs:20`
- **Visibility:** private

## Purpose

Windows has no zombie state: a running PID is listed by `tasklist`, and a PID that is not running is reported
as an INFO line that does not contain it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
