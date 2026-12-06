# `next`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/read_state.rs:88`
- **Visibility:** `pub`

## Purpose

The next state for one event, and the command the executor runs for it. A clip that arrives after a Stop, or
after the read was replaced, produces no command: nothing is queued for the card.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
