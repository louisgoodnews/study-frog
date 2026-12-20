# `check_size`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit/codec.rs:19`
- **Visibility:** `pub`

## Purpose

Reads the picture's dimensions from its header and refuses one above `MAX_PIXELS`, before the pixels are decoded.

## Parameters or fields

`bytes`: the picture file contents. `format`: the picture format.

## Returns

`Ok(())` when the picture may be decoded.

## Errors

`ServiceError::Invalid` when the header cannot be read or the picture is too large.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
