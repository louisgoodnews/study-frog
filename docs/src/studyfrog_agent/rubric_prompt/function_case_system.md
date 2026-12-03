# `case_system`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/rubric_prompt.rs:6`
- **Visibility:** `pub`

## Purpose

The instructions for checking one case's answer with the local model. The model works in two stages
in its reply: the choice first, then each rubric point against the justification alone. It ends with
one JSON object, read by [`parse_model_report`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
