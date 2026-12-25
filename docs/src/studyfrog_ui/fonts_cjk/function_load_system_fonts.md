# `load_system_fonts`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/fonts_cjk.rs:108`
- **Visibility:** `pub(super)`

## Purpose

Probes OS CJK font paths and loads the first readable font per script as `FontData::from_owned`.

Missing or unreadable files are ignored gracefully; identical paths (such as a shared `.ttc`)
are loaded only once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
