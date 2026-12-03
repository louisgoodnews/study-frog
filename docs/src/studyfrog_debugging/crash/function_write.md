# `write`

- **Kind:** function
- **Crate:** `studyfrog_debugging`
- **Source:** `src/crash.rs:51`
- **Visibility:** `pub`

## Purpose

Writes a report into a directory and returns the path of the file.

## Parameters or fields

- `dir`: the directory, created when missing.
- `report`: the report to write.
- `process_id`: the process that panicked, used in the file name.

## Errors

The I/O error when the directory or the file cannot be written.
