# `ScopeFilter`

- **Kind:** struct
- **Crate:** `studyfrog_logging`
- **Source:** `src/filter.rs:12`
- **Visibility:** `pub`

## Purpose

The rules and the default level, applied to every event that a layer sees.

## Notes

Implements `tracing_subscriber::layer::Filter`. It holds data only, so each sink can have its own copy.
