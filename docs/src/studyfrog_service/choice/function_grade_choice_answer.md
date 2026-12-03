# `grade_choice_answer`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/choice.rs:37`
- **Visibility:** `pub`

## Purpose

Grade `picked` (one flag per option, in option order) for item `uid` under `scheme` (STORY-0231).

A card's choice block is its front; a question's is its prompt. Returns an error when the item
is not a card or question, or when its prompt is not a usable choice block. The score is the
credited fraction; full credit is Correct (suggests Good), some credit Partial (Hard), none
Incorrect (Again).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
