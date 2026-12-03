# `sync`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/theme_apply.rs:122`
- **Visibility:** `pub`

## Purpose

Apply `a` when a setting that matters differs from what is installed. Nothing is touched while no look was
installed and the settings are the defaults, so a context that never had one (a test's) keeps egui's own.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
