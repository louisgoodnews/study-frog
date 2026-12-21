# `without_content_hash`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit_vault.rs:44`
- **Visibility:** private

## Purpose

Strips the `-xxxxxxxx` content hash that `store_image` appends to a picture's file name, so an edit is named after the picture (`map-1a2b3c4d` becomes `map`, and the edit is saved as `map-edited-…`).

## Parameters or fields

`stem`: a picture's file stem, without its extension.

## Returns

The stem without the hash suffix, or the stem unchanged when it has no 8-character hexadecimal suffix.

## Errors

None; the function cannot fail.

## Notes

Added to fix the edit file name, which previously carried the original's hash (`map-c9c1b4e1-edited-…`). Test: `an_edit_is_saved_as_a_new_file_and_the_original_stays` in `tests/image_edit.rs`.
