# `parse_directives`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/directive.rs:19`
- **Visibility:** `pub`

## Purpose

Parses a comma-separated list of directives into rules.

## Parameters or fields

- `text`: for example `info,my_crate::parser=debug,file:src/x.rs=trace`.

## Returns

The rules, in the order they were written.

## Errors

`DirectiveError` for an empty target or an unknown level.

## Notes

A bare level sets the application scope. Hyphens in crate names become underscores.
