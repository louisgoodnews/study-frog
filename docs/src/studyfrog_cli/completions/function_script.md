# `script`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/completions.rs:15`
- **Visibility:** `pub`

## Purpose

Returns the completion script for a shell, generated from the command definitions.

## Parameters or fields

- `shell`: bash, zsh, fish, or any other shell that `clap_complete` supports.

## Returns

The script as text, and the shell and the script as JSON data.
