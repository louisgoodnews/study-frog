# `open_file`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/sink.rs:28`
- **Visibility:** `pub`

## Purpose

Opens the rolling file writer.

## Errors

`InitError::File` when `keep` is zero, or when the directory cannot be created.

## Notes

Events are written by a background thread. The writer is lossy: when its queue is full, events are dropped rather than blocking the caller.
