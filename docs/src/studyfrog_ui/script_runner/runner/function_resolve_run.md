# `resolve_run`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/script_runner.rs:96`
- **Visibility:** `pub`

## Purpose

The run a typed `script run WHAT [ARGS]` asks for. A job's own name runs the job under that name.
A script that a job uses is run under the name typed, the file's name, with that job's access and
timeout; a script file of its own (`is_file`) runs with write access. `None` when there is neither.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
