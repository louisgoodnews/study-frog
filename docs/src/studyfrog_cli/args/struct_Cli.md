# `Cli`

- **Kind:** struct
- **Crate:** `studyfrog_cli`
- **Source:** `src/args.rs:12`
- **Visibility:** `pub`

## Purpose

The whole command line: the global `--format` flag and the optional command.

## Parameters or fields

- `format`: how to print the result, `text` or `json`.
- `command`: the command to run. `None` means the application greets.

## Notes

Clap derives the parser and the help from this type. The doc comment becomes the program's description.
