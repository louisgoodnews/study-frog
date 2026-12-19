# `PHASE_WAIT`

- **Kind:** const
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_window.rs:30`
- **Visibility:** `pub`

## Purpose

How long a phase may wait for the worker to finish before the next phase is applied anyway. Time, not
frames: a slow frame rate must not stretch one command into minutes.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
