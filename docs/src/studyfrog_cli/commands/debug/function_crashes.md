# `crashes`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/commands/debug.rs:59`
- **Visibility:** `pub`

## Purpose

Runs `debug crashes`: lists the crash reports in a directory, oldest first.

## Parameters or fields

- `dir`: the directory to read.

## Returns

One path per line as text, and the paths as JSON data. A missing directory has no reports.

## Errors

`CommandError` when the directory exists but cannot be read.
