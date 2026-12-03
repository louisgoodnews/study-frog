# `select_semantic_distractors`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/distractor.rs:102`
- **Visibility:** `pub`

## Purpose

Select top `count` candidates with highest cosine similarity to target,
excluding exact matches (case-insensitive or identical text).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
