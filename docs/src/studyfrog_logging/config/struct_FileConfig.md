# `FileConfig`

- **Kind:** struct
- **Crate:** `studyfrog_logging`
- **Source:** `src/config.rs:33`
- **Visibility:** `pub`

## Purpose

Where and how log files are written.

## Parameters or fields

- `directory`: created when missing.
- `prefix`: the file name prefix.
- `rotation`: how often a new file starts.
- `keep`: how many files to keep. Must be at least 1.
