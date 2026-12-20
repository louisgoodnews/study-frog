# `log_finish`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/speech_choice/ptt_timer.rs:52`
- **Visibility:** `pub`

## Purpose

Writes the time since the last release to the application log in `logs`, with the outcome of `event`. Nothing is
written when no release was stamped. A log that cannot be written is ignored: logging never fails the answer.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
