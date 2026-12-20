# `platform_app_home`

- **Kind:** function
- **Crate:** `studyfrog_config`
- **Source:** `src/platform_home.rs:10`
- **Visibility:** `pub`

## Purpose

The application home. On Windows the user data folder is `%LOCALAPPDATA%\studyfrog`. Elsewhere
the XDG rule of [`app_home`] applies unchanged. `STUDYFROG_HOME` wins on every platform.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
