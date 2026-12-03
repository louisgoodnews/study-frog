# `init`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/setup.rs:30`
- **Visibility:** `pub`

## Purpose

Installs the global subscriber for a configuration.

## Parameters or fields

- `config`: the logging configuration.

## Returns

A guard that must be kept alive.

## Errors

`InitError` for an invalid level or directive, an unusable log file, or a second call in the same process.
