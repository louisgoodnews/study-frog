# `validate`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/commands/config.rs:30`
- **Visibility:** `pub`

## Purpose

Runs `config validate <file>`: parses a JSON configuration file, then checks its level and directives.

## Parameters or fields

- `path`: the file to check.

## Errors

`CommandError` when the file cannot be read, does not parse, or holds an invalid level or directive.
