# `parse_model_report`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/rubric_eval/model_reply.rs:28`
- **Visibility:** `pub`

## Purpose

Parse the model's JSON (`choice_valid` and `criteria_results`, each with `criterion_text`,
`met` and `feedback`). Results are matched to the rubric by text, ignoring case; a criterion
the model did not mention is reported as not met.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
