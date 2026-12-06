# `query_range`

- **Kind:** function
- **Crate:** `studyfrog_graph`
- **Source:** `src/quadtree/query.rs:8`
- **Visibility:** `pub`

## Purpose

Queries all spatial items whose bounding rectangles intersect `range`.

Appends references to matching items into `results` without allocating tree nodes.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
