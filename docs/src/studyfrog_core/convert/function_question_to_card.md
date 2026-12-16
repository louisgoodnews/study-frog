# `question_to_card`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/convert.rs:22`
- **Visibility:** `pub`

## Purpose

Turn a question into a card. The reference answer is kept as the back. A card has no place for the question's
`accepted` answers, `rubric` or `min_score`, so they are not carried over (see the story's notes).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
