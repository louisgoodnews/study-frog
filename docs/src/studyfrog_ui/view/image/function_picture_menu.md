# `picture_menu`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/image.rs:95`
- **Visibility:** `pub(crate)`

## Purpose

The right-click menu of a vault picture in the preview: it asks for a rotated copy of the picture. The menu only queues a message; the copy is made by the effect.

## Parameters or fields

`ui`: the egui `Ui` of the menu. `path`: the vault-relative picture path. `out`: the message queue of the frame.

## Notes

Part of EPIC-094 slice 1 (crop and rotate). Related: `docs/src/studyfrog_ui/image_edit/` and the other items of the slice.
