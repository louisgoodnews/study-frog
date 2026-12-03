# `start_logging`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/lib.rs:83`
- **Visibility:** private

## Purpose

Installs the logging subscriber for a configuration.

## Returns

A guard that must be kept alive, or `None` when a subscriber is already installed in this process.

## Errors

A message when the configuration is invalid.
