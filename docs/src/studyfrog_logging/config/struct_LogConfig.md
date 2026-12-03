# `LogConfig`

- **Kind:** struct
- **Crate:** `studyfrog_logging`
- **Source:** `src/config.rs:46`
- **Visibility:** `pub`

## Purpose

The whole logging configuration, as plain data. It serialises to JSON.

## Parameters or fields

- `level`: the default level.
- `directives`: scope rules, such as `info,my_crate=debug`.
- `format`: the format of every sink.
- `console`: whether events go to stderr.
- `file`: the file sink, when enabled.
