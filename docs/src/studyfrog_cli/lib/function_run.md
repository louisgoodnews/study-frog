# `run`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/lib.rs:38`
- **Visibility:** `pub`

## Purpose

Runs a command line and returns the process exit code.

## Parameters or fields

- `args`: the arguments including the program name, as `std::env::args` yields them.

## Returns

0 on success, 1 on failure, 2 for a usage error.

## Notes

Installs the panic hook on every call, and the logging subscriber once per process. Output goes to standard output, and errors go to standard error.
