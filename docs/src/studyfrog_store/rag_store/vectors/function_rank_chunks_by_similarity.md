# `rank_chunks_by_similarity`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/rag_store/vectors.rs:56`
- **Visibility:** `pub`

## Purpose

Rank chunk embeddings by descending cosine similarity against a query vector,
returning at most `top_k` matches.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
