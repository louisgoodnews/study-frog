# `write_app_settings`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/app_config.rs:35`
- **Visibility:** `pub`

## Purpose

Write `app.toml` into `dir`, creating it. The write goes through a temporary file so a crash
cannot leave a half-written settings file.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
