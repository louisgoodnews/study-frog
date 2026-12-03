# `parse`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/commands/log.rs:16`
- **Visibility:** `pub`

## Purpose

Runs `log parse <directives>`: prints the scope rules that a directive string produces, one per line.

## Parameters or fields

- `text`: the directives.

## Returns

One line per rule as text, and the rules as JSON data.

## Errors

`CommandError` when the directives do not parse.
