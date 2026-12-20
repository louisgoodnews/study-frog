# `format_of`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit/codec.rs:12`
- **Visibility:** `pub`

## Purpose

Maps a file extension to the picture format that can be edited.

## Parameters or fields

`ext`: the file extension.

## Returns

The `ImageFormat` for png, jpg, jpeg or gif.

## Errors

`ServiceError::Invalid` for any other extension.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_service/image_edit/` and the other items of the slice.
