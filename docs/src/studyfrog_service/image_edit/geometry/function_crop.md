# `crop`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit/geometry.rs:9`
- **Visibility:** `pub`

## Purpose

Cuts the picture down to a rectangle. The sums are widened to 64 bits so that a rectangle near `u32::MAX` cannot wrap around and appear to fit.

## Parameters or fields

`image`: the source image. `rect`: the rectangle in pixels.

## Returns

The cropped image.

## Errors

`ServiceError::Invalid` when the rectangle is empty or reaches past the picture.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
