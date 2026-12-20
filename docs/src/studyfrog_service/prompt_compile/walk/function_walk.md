# `walk`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/prompt_compile/walk.rs:9`
- **Visibility:** `pub(super)`

## Purpose

Adds the piece of `node` (when it has a non-empty one), then walks on through the edges leaving the port it takes.
Only a condition takes a port other than 0: the first branch when the file's type matches its rule, else the second.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
