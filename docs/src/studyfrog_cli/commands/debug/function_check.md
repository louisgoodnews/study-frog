# `check`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/commands/debug.rs:36`
- **Visibility:** `pub`

## Purpose

Runs `debug check`: runs every health check.

## Returns

The per-check lines as text, and the outcomes as JSON data, when every check passes.

## Errors

`CommandError` listing each failed check, when at least one fails. This makes `debug check` exit with code 1.
