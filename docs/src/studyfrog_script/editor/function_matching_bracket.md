# `matching_bracket`

- **Kind:** function
- **Crate:** `studyfrog_script`
- **Source:** `src/editor.rs:143`
- **Visibility:** `pub`

## Purpose

The byte index of the bracket that matches the one at `at` (the bracket just before the cursor, or the one under
it), skipping string literals. `None` when there is no bracket there or no match.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
