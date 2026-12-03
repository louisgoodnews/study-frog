# `Command`

- **Kind:** enum
- **Crate:** `studyfrog_cli`
- **Source:** `src/args.rs:24`
- **Visibility:** `pub`

## Purpose

The top-level commands. Each variant is one command group, or one command.

## Notes

Dispatch is a single `match` in `dispatch.rs`. A new command means a new variant and a new arm there.
