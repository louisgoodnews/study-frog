# `list`

- **Kind:** function
- **Crate:** `studyfrog_debugging`
- **Source:** `src/crash.rs:63`
- **Visibility:** `pub`

## Purpose

Lists the crash reports in a directory, sorted by file name.

## Errors

The I/O error when the directory exists but cannot be read.

## Notes

A missing directory has no reports. Files that do not follow the report naming are ignored.
