# `assign`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/classroom_work/assignment.rs:9`
- **Visibility:** `pub`

## Purpose

Adds an assignment. Its id must be new, its text and rubric points non-blank (with at least one
rubric point), and every assignee a student. A group assignment needs at least one group, each
with two or more distinct members, and no participant may sit in two groups.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
