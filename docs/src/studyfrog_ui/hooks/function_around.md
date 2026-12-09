# `around`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/hooks.rs:9`
- **Visibility:** `pub`

## Purpose

Run `step` for `msg` and follow it with what the change makes necessary; the place the user was at before is
noted for the history. The state is changed in place: nothing moves it on each message, and the loop runs again
only when the step asks for a replay.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
