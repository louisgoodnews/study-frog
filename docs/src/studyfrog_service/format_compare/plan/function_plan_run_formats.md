# `plan_run_formats`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/format_compare/plan.rs:28`
- **Visibility:** `pub`

## Purpose

Give the items of a new Flip or Answer run their formats from their decks' assignments, and log them.

For each deck with the comparison on, the deck's items are assigned first if they have none (seeded with the
run's seed and logged). A queued item is then presented in its assigned format when the run can show that format
for it (`presented_format`); other items are not compared in this run. Returns how many items the run compares.
Exam and match runs are never compared, and decks with the comparison off assign and log nothing.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
