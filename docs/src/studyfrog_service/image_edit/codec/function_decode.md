# `decode`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit/codec.rs:30`
- **Visibility:** `pub`

## Purpose

Decodes picture bytes of a known format. Only the first frame of a GIF is decoded.

## Parameters or fields

`bytes`: the picture file contents. `format`: the picture format.

## Returns

The decoded image.

## Errors

`ServiceError::Invalid` when the bytes are not a readable picture of that format.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
