# `edit_picture`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/exec_import/picture_edit.rs:10`
- **Visibility:** `pub`

## Purpose

Performs a picture edit effect: makes the rotated copy in the open vault and reports the result as a message.

## Parameters or fields

`w`: the worker, which holds the open vault. `path`: the vault-relative picture path. `turn`: the turn.

## Returns

`Msg::Import(MsgImport::PictureEdited(..))` with the new path or the error text.

## Errors

Reports "no vault is open" when no vault is open.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_ui/image_edit/` and the other items of the slice.
