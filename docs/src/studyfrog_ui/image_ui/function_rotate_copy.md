# `rotate_copy`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/image_ui.rs:79`
- **Visibility:** `pub`

## Purpose

The user asked for a rotated copy of a vault picture. Returns the effect that makes it.

## Parameters or fields

`path`: the vault-relative picture path. `turn`: the turn.

## Returns

The effects to run: one `EffectImport::EditPicture`.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_ui/image_edit/` and the other items of the slice.
