# `list_markdown`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/vault.rs:27`
- **Visibility:** `pub`

## Purpose

Every `.md` file under `root`, sorted by relative path. Hidden entries (leading `.`), symlinks
and the help pages in [`WIKI_DIR`] are skipped.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
