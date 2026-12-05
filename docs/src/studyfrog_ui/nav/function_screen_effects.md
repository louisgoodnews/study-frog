# `screen_effects`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/nav.rs:15`
- **Visibility:** private

## Purpose

The effects of entering `screen`, applied in place. The effects that read the screen being left are computed
before the screen changes. Canvas, Help and Rehearse set up their own state by value and are handled in `navigate`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
