# `app_config_dir`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/app_config.rs:14`
- **Visibility:** `pub`

## Purpose

`$XDG_CONFIG_HOME/studyfrog`, else `$HOME/.config/studyfrog`. Pure: the caller passes the
environment values (empty values count as unset, as the XDG spec says).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
