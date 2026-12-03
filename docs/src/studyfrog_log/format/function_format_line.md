# `format_line`

- **Kind:** function
- **Crate:** `studyfrog_log`
- **Source:** `src/format.rs:12`
- **Visibility:** `pub`

## Purpose

Formats a record as `<unix_ms> <LEVEL> <target> <message> key=value ...`.
A value that is empty or contains whitespace, `=`, a quote, a backslash or a control character
is wrapped in quotes, with `"` and `\` escaped. Control characters are written as escapes so
that each record stays on one line.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
