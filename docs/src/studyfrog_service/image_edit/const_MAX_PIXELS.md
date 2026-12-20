# `MAX_PIXELS`

- **Kind:** const
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit.rs:10`
- **Visibility:** `pub`

## Purpose

Largest picture, in pixels, that an edit decodes. The header is read first, so an oversized picture is refused before any pixel is decoded.

## Errors

Refused with `ServiceError::Invalid` above this size.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
