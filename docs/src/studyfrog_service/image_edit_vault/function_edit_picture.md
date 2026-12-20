# `edit_picture`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit_vault.rs:13`
- **Visibility:** `pub`

## Purpose

Edits a vault picture and stores the result as a new file in `assets/`, named after the original. The original is not changed or removed, so the user keeps it.

## Parameters or fields

`session`: the open vault. `rel`: the vault-relative path, which must be under `assets/` with no `.` or `..` parts and a picture extension. `op`: the edit.

## Returns

The vault-relative path of the new file.

## Errors

`ServiceError::Invalid` for a path outside `assets/` or another type; `ServiceError::Io` when the file cannot be read or written; the errors of `apply`.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
