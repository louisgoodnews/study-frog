# `start_session`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_turns.rs:27`
- **Visibility:** `pub`

## Purpose

Creates a session grounded in `sources` (stacks, notes or lecture PDFs) and stores it. The id and
the creation time come from `ids`. Refused when the sources hold no text to teach from, or when
the participants have no teacher. No model is called.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
