# `report_of`

- **Kind:** function
- **Crate:** `studyfrog_debugging`
- **Source:** `src/hook.rs:43`
- **Visibility:** `pub`

## Purpose

Builds the crash report for one panic from the information the hook receives.

## Notes

The backtrace is captured here, inside the hook, so it shows the frames of the panic.
