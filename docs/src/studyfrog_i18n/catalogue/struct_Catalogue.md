# `Catalogue`

- **Kind:** struct
- **Crate:** `studyfrog_i18n`
- **Source:** `src/catalogue.rs:13`
- **Visibility:** `pub`

## Purpose

Every language bundle, the index of the selected language and the index of English.

Not `Send`: the default Fluent bundle keeps its memoizer in a `RefCell`. The UI thread owns it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
