# `app_home`

- **Kind:** function
- **Crate:** `studyfrog_config`
- **Source:** `src/paths.rs:33`
- **Visibility:** `pub`

## Purpose

`$STUDYFROG_HOME`, else `$XDG_DATA_HOME/studyfrog`, else `$HOME/.local/share/studyfrog`. Pure:
the caller passes the environment values (empty values count as unset).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
