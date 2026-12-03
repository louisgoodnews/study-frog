# `pdf_source_uid`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_material.rs:22`
- **Visibility:** `pub`

## Purpose

The id a lecture PDF is listed under in a session. A PDF has no id of its own in the vault, so the
id is a 128-bit fingerprint of its vault-relative path: the same path always gives the same id.
It is FNV-1a run twice with two seeds; it is not cryptographic, and a vault will not hold two
paths that collide. A crate was not used because a few lines cover this and the id must be stable.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
