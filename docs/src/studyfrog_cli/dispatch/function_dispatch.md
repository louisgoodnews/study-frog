# `dispatch`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/dispatch.rs:16`
- **Visibility:** `pub`

## Purpose

Runs one parsed command and returns its outcome.

## Parameters or fields

- `command`: the parsed command.
- `context`: the state that commands may read.

## Returns

The outcome of the command.

## Errors

`CommandError` when the command cannot do what it was asked.
