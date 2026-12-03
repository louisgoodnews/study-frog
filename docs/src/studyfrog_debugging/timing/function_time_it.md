# `time_it`

- **Kind:** function
- **Crate:** `studyfrog_debugging`
- **Source:** `src/timing.rs:8`
- **Visibility:** `pub`

## Purpose

Runs an operation, logs how long it took at debug level, and returns its result.

## Parameters or fields

- `name`: the name of the operation, used in the log.
- `operation`: the closure to run.

## Notes

A panic inside the operation skips the log line.
