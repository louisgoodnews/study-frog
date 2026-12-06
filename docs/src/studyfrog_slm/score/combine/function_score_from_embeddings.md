# `score_from_embeddings`

- **Kind:** function
- **Crate:** `studyfrog_slm`
- **Source:** `src/score/combine.rs:15`
- **Visibility:** `pub`

## Purpose

Combine embeddings into a score. `candidates` are the reference and the accepted answers,
`points` the rubric; each slice holds vectors already computed for those texts.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
