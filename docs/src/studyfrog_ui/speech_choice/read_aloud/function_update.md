# `update`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/speech_choice/read_aloud.rs:21`
- **Visibility:** `pub`

## Purpose

Moves the read-aloud control of the open run for one event and runs the command it needs. The synthesis goes to
the worker; playing and stopping happen here, on the thread that holds the output.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
