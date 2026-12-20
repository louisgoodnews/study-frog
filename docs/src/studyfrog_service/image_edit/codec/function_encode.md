# `encode`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit/codec.rs:36`
- **Visibility:** `pub`

## Purpose

Encodes an image in the given format. JPEG has no alpha channel, so the image is flattened to RGB first.

## Parameters or fields

`image`: the image. `format`: the target format.

## Returns

The encoded bytes.

## Errors

`ServiceError::Io` when the encoder fails.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
