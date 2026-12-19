# `language!`

- **Kind:** macro
- **Crate:** `studyfrog_i18n`
- **Source:** `src/embedded.rs:6`
- **Visibility:** private

## Purpose

One language's source as `(tag, Fluent text)`: the nine `.ftl` files under `locales/<tag>/`, joined in order. Every
language has the same file names, so a new language is one `language!` line in `SOURCES`.

## Notes

Written from the `///` comment. Add parameters, returns, errors and an example from
[item-doc.md](/docs/templates/item-doc.md) as the item needs them.
