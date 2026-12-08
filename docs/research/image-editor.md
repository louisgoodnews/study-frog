# Image editor inside the application: research for EPIC-094

Date: 2026-12-07. Status: research for owner review. Epic: EPIC-094 (image editor), related EPIC-093 (inline images
in item Markdown). No code was changed, built or run. Only reading and grep were used (the C: drive is full).

## 0. Summary and recommendation

- **Much of EPIC-093 already exists.** Pictures can be added to a note, card or question, copied into the vault's
  `assets/` folder and shown inline. EPIC-094 can build on that path rather than add a second one.
- **Recommendation:** build a small, non-destructive editor in the existing dialog system. Version 1 does crop,
  rotate by 90 degree steps, flip and resize, using the `image` crate that is already in the workspace. Save the
  result as a new asset and point the Markdown at it. Keep the original file.
- Text annotation needs a glyph rasteriser. Defer it and decide on the crate by ADR. Rectangle marks are small enough
  to build ourselves.

## 1. What the UI offers today (panels, modals, dialogs)

| Need | Existing piece | Path |
|---|---|---|
| Dialog over a dimmed window | `egui::Modal` in `view::modal::draw`. Escape or a click outside closes it. Width is set per variant (560 default, 620/720/780 for larger ones) | `crates/studyfrog-ui/src/view/modal.rs` lines 15 to 40 |
| Modal state enum | `Modal` with variants such as `Create`, `Vault`, `PdfExport`, `LearnEditor` (780 px wide). A new variant goes here | `crates/studyfrog-ui/src/modal_types.rs` line 10 (file is 229 lines, over the 150-line rule, on the shrinking baseline) |
| Closing a modal | `ModalMsg::Close`, and `should_close()` on the response | `crates/studyfrog-ui/src/view/modal.rs` line 40 to 48 |
| Large editor inside a modal | `LearnEditor` modal, a full editor in a 780 px dialog | `crates/studyfrog-ui/src/learn_editor/`, `view/learn_editor` |
| Small fixed dialogs | `egui::Window` with Enter and Escape handling | `crates/studyfrog-ui/src/view/folders/dialogs.rs` lines 21 to 60 |
| Side panels and splits | `view/pdf_split.rs` (Alt-key layouts), `view/pdf_side.rs` | `crates/studyfrog-ui/src/view/` |
| Picture on a canvas with drag | Image occlusion editor: draws a picture and lets the user drag rectangles on it, 63 lines | `crates/studyfrog-ui/src/view/occlusion_edit/canvas.rs` |

Versions (workspace `Cargo.toml` lines 92 to 95 and `Cargo.lock`): `eframe 0.37.0` (features `accesskit`, `glow`,
`wayland`, `x11`), `egui 0.37.0`, `egui_extras 0.37.0` (features `image`, `file`), `egui_kittest 0.37`, `image 0.25`
(features `png`, `jpeg`, `gif`; `default-features = false`).

Recommendation for the UI: a new `Modal::ImageEdit` variant, shown with `egui::Modal` at about 780 px like
`LearnEditor`. The editor is a new module, not a change to `modal_types.rs`, which is already over the line limit.

## 2. Image editing features

Crate facts checked: `image 0.25.10` (in the registry cache) provides `imageops::crop_imm`, `rotate90`, `rotate180`,
`rotate270`, `flip_horizontal`, `flip_vertical` and `resize` with `FilterType` (Lanczos3 and others). Those need no
extra features. It does not rotate by an arbitrary angle (that is in `imageproc`, not used here).

| Feature | Build or buy | Why |
|---|---|---|
| Crop (rectangle, drag or keyboard) | Use `image::imageops::crop_imm` | Standard, already a dependency. The crop rectangle UI is ours. |
| Rotate 90, 180, 270; flip | Use `image::imageops` | Exact, lossless, already available. |
| Resize (by percent or to a width) | Use `image::imageops::resize` (Lanczos3 for final, a faster filter for previews) | Standard. |
| Arbitrary-angle rotate | Defer. If needed, build bilinear sampling (about 60 lines) | Not in v1. Building it is small, but it is a separate decision. |
| Rectangle and line marks (baked into pixels) | Build (about 150 lines: fill, outline, line by Bresenham) | Small and specific to our data. Shown with egui painter while editing. |
| Freehand strokes | Build later, same rasteriser | Not in v1. |
| Text labels baked into pixels | **Buy a small rasteriser** (`ab_glyph`, version 0.2.32, is in the local registry cache but not in `Cargo.lock`; `fontdue` is the other common choice) | Glyph rasterising is a hard general problem (P10 keeps crates for those). Needs a new dependency, so an ADR. Check the font licence of the bundled fonts first. |
| Undo and redo | Build: a stack of snapshots of the op list | Simple; keeps the original untouched. |
| PNG/JPEG encode | Use `image` (`png`, `jpeg` features; `jpeg` is enabled) | Already there. |

Not checked: whether `egui` or `epaint` exposes glyph rasterising for reuse. If it does, text could be baked without a new
crate; this needs a look at `epaint`'s public API before the ADR.

## 3. Storage: where edited images go, and the link to EPIC-093

What exists:
- `crates/studyfrog-service/src/images.rs`: `add_image` copies a picture (png, jpg, jpeg, gif) into `assets/`. The
  name is `<slug(stem)>-<hash of bytes, 8 hex>.<ext>`. The same bytes reuse the same file. The limit is 20 MB on the
  file size (`MAX_IMAGE_BYTES`). `store_image(session, stem, ext, bytes)` writes bytes the same way.
- `crates/studyfrog-ui/src/images.rs`: `image_markdown(rel)` returns `![alt](assets/…)`. `image_uri` allows only plain
  vault-relative paths with picture extensions.
- `crates/studyfrog-ui/src/exec_import.rs` lines 166 to 178: the picker, then `add_image`, then a message back to the
  UI. This is the pattern to copy for the editor's load and save (work done off the UI path, result as a message).
- The original is never changed today. Images are copied in and not edited.
- `docs/specs/image-occlusion.md`: the picture file is never changed; edits (masks) live in front matter. Same idea.

Proposal (non-destructive):
1. Save an edited image with `store_image` as a **new** asset (for example `assets/<stem>-edited-<hash>.png`). The
   content hash means no collision and no overwrite of the original.
2. Point the Markdown at the new file. The original stays in `assets/` and stays referenced by any other note that
   uses it. "Remove the original" is a separate, explicit action (not in v1).
3. Version 2: keep the edit recipe (ops list: crop, rotate, marks) in a sidecar file beside the edited image, so the
   user can re-open and change the edit without losing quality. This is the same idea as the PDF marks sidecar in
   `docs/research/pdf-ink-and-recognition.md` section 2.
4. Open point for EPIC-093: whether the vault backup and export include `assets/` in full. The acceptance criteria of
   EPIC-093 ask for it. Not checked in this note; check `crates/studyfrog-service` backup code before the first child task.
5. Open point: a file rename in the app does not touch Markdown links to `assets/`. Not checked.

## 4. Performance: decoding, scaling and responsiveness

What the code does today (risk for large images):
- `egui_extras` 0.37.0, `src/loaders/image_loader.rs` lines 92 to 120 (cargo registry): the image loader decodes the
  whole file with `image::load_image_bytes` at full size, and `SizeHint` is ignored. The decode runs inside the first
  `try_load_texture` call, which happens on the UI thread in `view/image.rs` (`draw_image`, `vault_texture`).
- `view/image.rs` uploads the full-size texture. There is no downscale.
- `crates/studyfrog-service/src/images.rs` checks only the file size (20 MB), not the decoded pixel count. A 20 MB PNG
  or JPEG can decode to far more than 20 MB of RGBA. Example: 8000 by 6000 pixels is 48 million pixels, about 192 MB
  of RGBA.
- Reference for a limit: `studyfrog-pdf/src/limits.rs` line 15, `MAX_RENDER_PIXELS = 36_000_000`, and `view/pdf_page.rs`
  `max_milli` uses it with `max_texture_side`. The PDF viewer has the right shape: a pixel budget, a worker that
  renders, and a texture cap.

Proposal:
1. Read the image header first (`ImageReader::into_dimensions`), and refuse above a pixel cap (propose a number to
   measure, starting from `MAX_RENDER_PIXELS`). Do this before any full decode.
2. Decode and resize on a worker thread (the `exec_import` pattern). The editor works on a preview capped at a long
   side of about 2048 px (to measure). Full resolution is decoded only for the final save.
3. The on-screen texture is capped by `max_texture_side` and by the widget's size, as in `pdf_page.rs`.
4. Keep the edit operations as values (crop rectangle, rotation, marks). Changing them does not re-decode the source.
   Re-run only the preview ops on drag, and the full ops on save.
5. No allocation per frame in the paint path (P7). Preview buffers are reused.

What to measure on the reference machine (Intel Core i5-10210U, 8 logical CPUs, per `docs/guides/BENCHMARKING.md`
and ADR 0014). Do not set numbers before the measurement:
- Header read, full decode and preview resize time for JPEG and PNG at 3, 12 and 48 megapixels (`criterion`, in the
  crate's `benches/`).
- Peak heap during edit (`dhat`, as the guide suggests). Allocator counting is not automated.
- Frame time while dragging a crop on a 12 MP preview (egui frame timing; the 16.6 ms frame is the reference used in
  the guide). Record it as a budget only after a decision, per DEC-0006.
- Time from "Edit" click to first preview, on a cold start and warm.

## 5. Keyboard access and accessibility (what exists)

- Dialogs: `egui::Modal` closes on Escape (`view/modal.rs`). Folder dialogs handle Enter to confirm and Escape to cancel
  (`view/folders/dialogs.rs` lines 46 to 56), using `ui.input(|i| i.key_pressed(..))`.
- Consumed keys: `view/console/code.rs` lines 118 to 121 use `consume_key(Modifiers::NONE, …)` so that they do not reach
  other widgets. The same tool is available for crop arrows.
- Screen readers: `eframe` has the `accesskit` feature on. `view/pdf_page.rs` line 123 labels the page image with
  `WidgetInfo::labeled(Role::Image, …)`. The editor should do the same for the picture and the crop values.
- Shortcuts: the app has custom shortcuts (the Alt-based ones in `view/pdf_split.rs` lines 56 to 62). A shortcut
  table is in `docs/specs/appearance.md` (shortcuts are the app's own; egui's are off).
- Not checked: whether an undo shortcut (Ctrl+Z) exists anywhere in the UI. The editor needs its own.

Proposal for the editor: arrow keys move the crop edge (Shift for bigger steps), Tab moves between controls, Enter
applies, Escape cancels (and asks if unsaved, as `modal_discard.rs` does), Ctrl+Z and Ctrl+Y undo and redo. Every
control has a label, and rotate and flip have buttons as well as keys. Tests: `egui_kittest` run through
`update(State, Msg)`, as the project rules ask.

## 6. Scope split and proposed child tasks

Minimal first version (MVP): crop, rotate by 90 steps, flip, and resize, with keyboard access; saved as a new asset
next to the original; Markdown updated. No text, no marks, no arbitrary rotation.

Later versions:
- v2: rectangle and line marks (baked), undo and redo, the edit recipe sidecar.
- v3: text labels (after the crate decision in an ADR), freehand strokes, arbitrary-angle rotate (if needed).

Proposed TASK list, in dependency order (titles and one-line scope; not created as files):
1. **Record the storage decision for edited images** (DEC): edited image is a new content-hashed asset; original kept;
   recipe sidecar deferred. Check backup and export coverage of `assets/` first. Blocks 4 and 5.
2. **Header check and pixel cap before decode** (`studyfrog-service/src/images.rs`): refuse images over the cap, with a
   test. Blocks 3. Fixes a gap in the current picture path.
3. **Pure edit ops** (new module in `studyfrog-service` or a new domain crate, see ADR question): crop, rotate 90/180/270,
   flip, resize on RGBA, with unit tests and a `proptest` for dimensions and identity.
4. **Off-thread load and preview** (`exec_import` pattern): decode and preview on a worker, result as a message; criterion
   bench on the reference machine.
5. **Editor modal shell** (`Modal::ImageEdit` in a new file under 150 lines): layout, Escape, Enter, labels; no
   operations yet beyond showing the preview.
6. **Crop and rotate controls with keyboard** (arrow keys, buttons, labels), tested with `egui_kittest`.
7. **Save as new asset and update the Markdown reference** (uses `store_image`; `ImageTarget` gets an "edit" result).
8. **Measure and record** the performance numbers from section 4 in the benchmark guide's table, before any budget is set.
9. **MVP release note** (CHANGELOG) and STATUS update. Then the v2 tasks: marks with undo, then the recipe sidecar.
10. **Crate decision for text** (ADR, glyph rasteriser or `epaint` reuse), then **text labels** (v3).

## 7. Main risks

- Decoding a large image on the UI thread (today's path, section 4). Mitigation: task 2 and 4.
- Pixel-count blow-up from a small file: task 2.
- New dependency for text (glyph rasteriser): needs an ADR and a licence check of the fonts.
- Non-destructive storage grows `assets/` with edited copies. Mitigation: content-hash reuse, and a later cleanup
  of unused assets (not in scope; needs a reference scan of Markdown).
- Line limits: new files must stay within 150 lines; `modal_types.rs` (229) and other large files are on a shrinking
  baseline and must not grow.
- Undo must not change the original file. Covered by saving only on explicit "Save".

## 8. Not checked

- Backup and export code for `assets/` (EPIC-093 acceptance criterion).
- Whether `epaint` exposes glyph rasterising for reuse.
- Whether an undo shortcut exists elsewhere in the UI.
- The licence of the bundled fonts (needed before text baking).
- Real timings. None were measured; the C: drive is full and no build was run.
