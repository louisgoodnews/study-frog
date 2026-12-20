# `rename`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/prompt_file/steps.rs:43`
- **Visibility:** `pub(super)`

## Purpose

Renames the open saved prompt to the typed name. Refused without an open prompt, with unsaved changes (the file would
not hold them), or for a name that is not usable; a taken name is refused by the service.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
