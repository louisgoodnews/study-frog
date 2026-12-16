# `restore_backup`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/restore/unpack.rs:22`
- **Visibility:** `pub`

## Purpose

Unpack a backup into `target`, a folder that does not exist yet or is empty. With `config_dir` set,
the settings (and keys) in the backup replace the current ones, which are kept next to them.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
