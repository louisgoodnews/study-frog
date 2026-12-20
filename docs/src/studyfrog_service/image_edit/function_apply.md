# `apply`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit.rs:47`
- **Visibility:** `pub`

## Purpose

Applies an edit to the picture bytes and returns the edited picture in the same format. Pure: it touches no vault and no display.

## Parameters or fields

`bytes`: the picture file contents. `ext`: the file extension (png, jpg, jpeg or gif, any case). `op`: the edit.

## Returns

The edited picture's bytes, encoded in the source format.

## Errors

`ServiceError::Invalid` for other types, unreadable bytes, an oversized picture or a crop outside the picture; `ServiceError::Io` when encoding fails.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
