# `select_semantic_distractors_excluding`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/distractor.rs:54`
- **Visibility:** `pub`

## Purpose

Select top `count` candidates with highest cosine similarity to `target_embedding`,
excluding candidates that match any string in `exclude_texts` (case-insensitive or identical text)
and deduplicating candidates amongst each other (case-insensitive).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
