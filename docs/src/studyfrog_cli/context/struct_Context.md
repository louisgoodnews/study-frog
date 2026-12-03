# `Context`

- **Kind:** struct
- **Crate:** `studyfrog_cli`
- **Source:** `src/context.rs:18`
- **Visibility:** `pub`

## Purpose

Everything a command may read: the logging configuration, the registered snapshots, the health checks and the crash directory.

## Notes

Built once per process by `context_of`. Commands read it and never write it.
