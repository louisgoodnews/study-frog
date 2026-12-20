# `valid_name`

- **Kind:** function
- **Crate:** `studyfrog_config`
- **Source:** `src/prompt_graph/file_name.rs:9`
- **Visibility:** `pub`

## Purpose

Whether a prompt name can be a file name on every platform: non-empty, at most [`NAME_MAX`] characters, no control
character and none of `/ \ : * ? " < > |`, no leading dot, and no space or dot at either end.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
