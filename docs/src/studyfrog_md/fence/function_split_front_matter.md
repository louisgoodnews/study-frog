# `split_front_matter`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/fence.rs:30`
- **Visibility:** `pub`

## Purpose

Split `---\n<yaml>---\n<body>`. `None` when the file does not start with a fence or the
closing fence is missing. A leading BOM, CRLF line endings and a closing fence at end of
file without a trailing newline are accepted.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
