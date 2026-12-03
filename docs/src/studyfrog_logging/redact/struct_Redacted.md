# `Redacted`

- **Kind:** struct
- **Crate:** `studyfrog_logging`
- **Source:** `src/redact.rs:12`
- **Visibility:** `pub`

## Purpose

Wraps a value so that it never reaches a log sink in plain form.

## Notes

Log the wrapper, not the value: `info!(token = %Redacted(secret))`.
