---
id: EPIC-093
type: epic
title: "Inline images in item Markdown"
status: done
resolution: completed
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [markdown, images]
created: 2026-12-07
updated: 2026-12-24
---

# EPIC-093: Inline images in item Markdown

## Summary

Items (cards, notes and the like) hold Markdown. Let a user place an image inside that Markdown, so that the image
shows in the item where the text refers to it. The image is stored with the vault, not linked to an outside file
that may move or disappear.

## Acceptance criteria

- [x] An item's Markdown can reference an image stored in the vault, and the image renders inline
- [x] Images are stored in the vault with a stable reference, and survive export and import
- [x] A missing or unreadable image shows a visible placeholder, not a crash or a blank gap
- [x] Image size stays within a measured memory budget on the reference machine
- [x] Image references survive a vault backup and restore

## Resolution

Completed (`2026-12-24`). Delivered content-hashed vault image storage under `assets/` (`studyfrog-service/src/images.rs`), inline rendering via `studyfrog-ui/src/view/image.rs` (`preview::draw_blocks`), localized placeholders for missing/loading/outside/unreadable images (`picture-*` keys, `tests/image_render.rs`), scoped export and round-trip import (`xfer_export/referenced_images.rs`, `tests/xfer_scoped_pictures.rs`, `tests/xfer_pictures_round_trip.rs`), backup and restore (`tests/backup_pictures.rs`), and the `DEC-0102` + `DEC-0104` memory budget and background worker decode (`picture_budget.rs`, `picture_cache.rs`, `picture_card.rs`, `picture_load.rs`, `picture_worker.rs`: max 1600 px on long side, 24 Mpx header refusal, 64 MiB LRU cache, 32 MiB/card cap, CPU copy dropped after upload).

Measured in `--release` on Windows 11 (`LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`) via `picture_budget_bench`:
- `1600x1200`: `decode=32.74 ms`, `upload+frame=6.88 ms`
- `6000x4000`: `decode=730.05 ms`, `upload+frame=5.80 ms` (scaled to `1600x1066`)
- `24Mpx+`: `decode=0.55 ms`, `tex=None`
- Memory delta: `delta_heap=13.83 MiB`, `delta_working_set=14.27 MiB` (well within the 160 MiB `DEC-0102` cap).

## Notes

The image editor that creates or changes these images is tracked in EPIC-094. The Markdown syntax, the storage
location and the decoding crate are open questions for research (see the research note this epic will link to).

### Research already in the code (AGT-237, 2026-12-20)

- Syntax: `![alt](path)` is already parsed (`studyfrog-md` `Link::Image`), so no new Markdown syntax is needed.
- Storage: pictures are copied into the vault's `assets/` folder by `studyfrog-service` `images.rs`
  (`add_image`, `store_image`), named from the file stem and a content hash, so a copy is reused. This is
  STORY-0044, done. The storage location in `assets/` is therefore a decision to confirm, not an open question.
- Display: `studyfrog-ui` `view/image.rs` `draw_image` loads through `egui_extras` image loaders from a `file://`
  address that `images.rs` `image_uri` builds, and shows `[picture: ...]` text for a missing or unreadable
  picture. Preview, editor, rehearsal and hint all draw through `preview::draw_blocks`.
- Backup: `backup/vault_prefix.rs` `vault_files` walks the whole vault, so `assets/` is archived with it.
- Decoding crate: egui_extras (already a dependency). No new crate was added.
- Build vs buy: no new dependency. Reusing `egui_extras` and the existing `zip` writer is smaller than a
  custom decoder, and decoding is a hard general problem (P10 keeps crates for those).

### Slice 1 (done, code only, not built per DEC-0087): scoped export carries referenced pictures

Gap found: `export_bundle` with a stack scope collected only files under the stack folder, so an item whose
picture lives in `assets/` lost it in a stack's JSON, ZIP or Markdown export. Fix: `xfer_export/referenced_images.rs`
`add_referenced_pictures` adds every `![..](path)` picture named by the in-scope items, resolved with the PDF
export's `resolve_image_file` (now `pub(crate)`). Test: `tests/xfer_scoped_pictures.rs`. CHANGELOG line under Fixed.

### Status of the remaining slices (AGT-260, 2026-12-20, code read on main 4844f237)

Slices 2 to 4 and the memory budget are on main; this section replaces the earlier plan.

- **Criterion 5, backup and restore:** done. `tests/backup_pictures.rs` (commit 2dc46485) backs up and restores
  `assets/` and the reference.
- **Criterion 2, export and import:** done. `tests/xfer_pictures_round_trip.rs` (commit 2dc46485) imports a stack
  ZIP into a second vault and checks the picture under `assets/`.
- **Criterion 3, placeholders:** done. The `picture-*` texts come from the catalogue (`check_literals` at 1648);
  `tests/image_render.rs` covers an outside picture and a missing or unreadable one.
- **Criterion 4, memory budget:** implemented under DEC-0102 (`picture_budget.rs`, `picture_cache.rs`,
  `picture_card.rs`, `picture_load.rs`) and the decode moved to one worker thread under DEC-0104
  (`picture_worker.rs`, `picture_schedule.rs`, `picture_decode.rs`). Not measured: the first-frame upload cost and
  the texture bytes on the owner's machine are open. No `#[ignore]` budget test exists yet; add one only after a
  measurement is planned. The QUESTION of 2026-12-20 is answered by DEC-0102 (the figures there are conventions
  set by the research agent at the owner's request, to be confirmed by measurement).
- **Criterion 1, inline render:** covered by `tests/image_render.rs`.
- **Open for the coordinator:** the measurement on the reference machine (BENCHMARKING.md), and closing the epic
  (`status`, `resolution`, `commits`) through the coordinator. No code slice is left that is not owner-blocked.
