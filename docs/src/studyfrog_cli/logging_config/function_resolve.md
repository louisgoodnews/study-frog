# `resolve`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/logging_config.rs:28`
- **Visibility:** `pub`

## Purpose

Returns the configuration in effect: the file (or the defaults), then the directives from
`env`, then the level and directives from `flags`. Each later source replaces only what it sets.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
