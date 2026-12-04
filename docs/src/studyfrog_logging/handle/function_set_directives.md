# `set_directives`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/handle.rs:36`
- **Visibility:** `pub`

## Purpose

Replaces the rules with those parsed from `text`, such as `info,my_crate::parser=trace`.
Events logged after the call follow the new rules. On a parse error nothing changes.

# Errors

Returns [`DirectiveError`] when a directive does not parse.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
