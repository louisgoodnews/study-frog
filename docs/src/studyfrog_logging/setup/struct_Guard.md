# `Guard`

- **Kind:** struct
- **Crate:** `studyfrog_logging`
- **Source:** `src/setup.rs:19`
- **Visibility:** `pub`

## Purpose

Keeps the file writer alive. Drop it at the end of the program, so that pending events are flushed.

## Notes

Dropping it early loses the events that have not yet reached the file.
