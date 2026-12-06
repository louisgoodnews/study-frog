# `suggest`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/reading/suggest.rs:37`
- **Visibility:** `pub`

## Purpose

The suggestion for one item, if its reading time says something its rating does not.

A fast read of a known item rated Good becomes Easy; a fast read of a new item rated Good or Easy
becomes Hard (it went by too fast to have been read). A slow read lowers a Good to Hard and an
Easy to Good: the struggle shows even if the answer came in the end. A low rating is never softened.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
