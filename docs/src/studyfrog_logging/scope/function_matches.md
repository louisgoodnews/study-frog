# `matches`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/scope.rs:28`
- **Visibility:** `pub`

## Purpose

Returns true when an event at a site belongs to a scope.

## Parameters or fields

- `scope`: the scope to test.
- `site`: where the event was emitted.

## Notes

A file scope matches on a path boundary, so `src/a.rs` does not match `xsrc/a.rs`.
