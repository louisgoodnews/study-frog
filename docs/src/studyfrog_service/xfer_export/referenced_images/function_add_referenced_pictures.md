# `add_referenced_pictures`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_export/referenced_images.rs:14`
- **Visibility:** `pub(super)`

## Purpose

Adds the pictures that `items` name in their text or answer to `files`, skipping any already there.
A name that does not resolve to a file in the vault is left out, as a missing picture is shown.

## Parameters or fields

- `root`: the vault root the picture paths resolve against.
- `items`: the bundle's items, scanned for `![..](path)` references.
- `files`: the bundle's files, extended in place, capped at `MAX_FILES`.

## Notes

Added for EPIC-093. A stack export collects only the files under the stack's folder, while pictures live in
`assets/`. Resolution uses `resolve_image_file`, which is shared with the PDF export.
