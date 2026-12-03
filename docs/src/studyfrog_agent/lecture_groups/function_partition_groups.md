# `partition_groups`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/lecture_groups.rs:7`
- **Visibility:** `pub`

## Purpose

Splits `members` (participant indices, in order) into groups of `size`. A group never has fewer
than two members: a lone remainder joins the last group. Returns no groups when `size` is below two
or there are fewer than two members.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
