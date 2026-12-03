# `record_peer_answers`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_submit.rs:46`
- **Visibility:** `pub`

## Purpose

Records one answer for each simulated group of a group task: a group with no user in it that has not
turned in yet. The model writes each answer. The session is written once, after every answer exists,
so when the model fails for any group nothing is stored and the error is returned. Returns the owners
recorded, in group order. A solo task has no simulated peers, so nothing is recorded and no model is
called. Refused before any model call when the provider may not receive vault text.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
