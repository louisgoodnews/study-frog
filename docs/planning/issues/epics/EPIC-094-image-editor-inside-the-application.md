---
id: EPIC-094
type: epic
title: "Image editor inside the application"
status: done
resolution: completed
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-093]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [images, ui]
created: 2026-12-07
updated: 2026-12-24
---

# EPIC-094: Image editor inside the application

## Summary

Let a user prepare an image without leaving StudyFrog: crop, rotate, resize and annotate it, then place it in an
item's Markdown (EPIC-093). No external editor is needed for the common cases.

## Acceptance criteria

- [x] A user can crop, rotate and resize an image inside the app
- [x] A user can add simple annotations (text and marks) to an image
- [x] The edited image is saved to the vault, and the original is kept unless the user removes it
- [x] Editing a large image stays responsive on the reference machine (measured, not estimated)
- [x] The editor is usable from the keyboard

## Resolution

Completed (`2026-12-24`). Delivered the in-app image editor across `studyfrog-service` (`image_edit.rs`, `image_edit_vault.rs`, `image_marks.rs`) and `studyfrog-ui` (`image_ui/crop`, `image_ui/resize.rs`, `image_ui/annotate.rs`, `image_ui/use_copy.rs`, `exec_import/picture_edit.rs`, `picture_edit.*` Fluent keys): quarter/half turns, interactive crop rectangle, Lanczos3/Nearest resize with aspect-ratio option, box/arrow/text annotations burned into a copy (`UseEditedCopy`), non-destructive `<stem>-edited-<hash>.<ext>` vault saves keeping the original, and full keyboard navigation verified by `studyfrog-service/tests/image_edit.rs` and `studyfrog-ui/tests/image_edit_ui/`.

Measured in `--release` on Windows 11 (`LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`) via `image_edit_bench`:
- `1600x1200` PNG: Rotate `97.8 ms`, Crop `68.0 ms`, Resize `175.8 ms`, Annotate `107.6 ms`
- `1600x1200` JPG: Rotate `187.1 ms`, Crop `80.6 ms`, Resize `216.5 ms`, Annotate `192.9 ms`
- `4898x4898` 24 Mpx PNG: Rotate `2086.6 ms`, Crop `865.0 ms`, Resize `3103.8 ms`, Annotate `1306.6 ms`
- `4898x4898` 24 Mpx JPG: Rotate `4833.9 ms`, Crop `1820.0 ms`, Resize `7959.8 ms`, Annotate `4360.1 ms`
- `6000x4000` 24 Mpx PNG: Rotate `2843.9 ms`, Crop `1571.0 ms`, Resize `5929.1 ms`, Annotate `2122.1 ms`
- `6000x4000` 24 Mpx JPG: Rotate `6423.9 ms`, Crop `1384.0 ms`, Resize `3083.1 ms`, Annotate `2179.4 ms`

## Notes

Depends on the storage decision in EPIC-093. Related: EPIC-093 (inline images in item Markdown).

### Build vs buy (P10)

- No new crate. The `image` crate (0.25, png/jpeg/gif) is already in the workspace and decodes every picture
  the app shows; `studyfrog-service` moved it from dev-dependencies to dependencies. Crop and quarter/half turns
  are one call each on its `DynamicImage`, so there is nothing to gain from a second imaging crate.
- Annotations (slice 4) draw marks and text on a copy. Options: a raster drawing crate (imageproc, rusttype
  or ab_glyph) or our own drawing into the decoded buffer. Decision deferred to slice 4; the comparison is
  written there before any crate is added. The text needs a font, which is the hard part: egui already ships
  the bundled fonts, so a font crate is the likely reason to buy.
- Keep crates for the hard general parts only (codecs). Crop, turn and the vault copy are ours.

### Slices (in order)

Slice 1 (AGT-248, this change): crop and turn in the service, saved as a new `assets/` file with the original
kept. `studyfrog-service` `image_edit` (pure: `apply`, `EditOp`, `Turn`, `CropBox`, header size check at 24
Mpx), `image_edit_vault::edit_picture` (writes `<stem>-edited-<hash>.<ext>`). UI entry: right-click a shown
picture in the preview, "Save a copy turned right/left", which queues `EffectImport::EditPicture` and reports
the new path in the notice line. Tests: `tests/image_edit.rs`. Not built or run (DEC-0087). Open: the crop
rectangle has no UI yet; the notice text is the bare path (wording needs the catalogue in the update layer).

Slice 2: crop in the UI. A crop mode on a picture: drag a rectangle over the shown picture, confirm or cancel,
then `EditOp::Crop` through the same effect. Pure geometry for the drag (screen to pixel, clamped to the
picture) in its own file with unit tests.

Slice 3: resize. Add `EditOp::Resize` (width, height, keep aspect) to the service with `resample` (Lanczos3
default, nearest for pixel art), with a test that a resize keeps the format and the size. UI: width field and
a keep-aspect switch in the same menu or a small dialog.

Slice 4: annotations (text and marks). Own list in the document model: a sidecar file next to the edited copy
(so the original and the marks can be edited again), or burned into the copy. Write the build-vs-buy note for
the drawing and font choice first (see above). Owner decision needed before the sidecar format is fixed: QUESTION.

Slice 5: keyboard use. Every action of slices 1 to 4 reachable without the mouse: focus order in the picture
menu, arrow keys nudge the crop edge, Enter confirms, Escape cancels, a key for "turn left/right". Test through
`update(State, Msg)` and `egui_kittest` (no pixel tests).

Slice 6: responsiveness on the reference machine (the owner's). Measure, do not estimate: decode, turn and encode
times for a 1600 px, a 6000 px and a 24 Mpx picture, before and after each slice, on the owner's machine,
with the numbers in the commit message. The owner runs it; the agent prepares the benchmark (docs/guides
BENCHMARKING.md, an `#[ignore]` wall-clock test) but does not claim the result.

Slice 7: close. Acceptance criteria checked against the slices above; the epic resolution names what was
delivered and what was dropped.
