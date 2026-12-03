# `tail`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/commands/log.rs:28`
- **Visibility:** `pub`

## Purpose

Runs `log tail <file>`: prints the last lines of a log file.

## Parameters or fields

- `path`: the file to read.
- `count`: how many lines to print.

## Errors

`CommandError` when the file cannot be read.
