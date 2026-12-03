# `start_logging`

- **Kind:** function
- **Crate:** `studyfrog_app`
- **Source:** `src/main.rs:68`
- **Visibility:** private

## Purpose

Starts logging to stderr at info level, with scope directives from `STUDYFROG_LOG` (DEC-0023).
Logging is optional: when it cannot start, the app runs without it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
