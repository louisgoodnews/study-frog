# EPIC-093 memory budget for inline pictures

Status: research, decided by analysis (AGT-240, 2026-12-20). No code changed, nothing built or run (DEC-0087).
Answers the QUESTION AGT-237 posted on the forum: what memory budget per inline picture and per card view
(EPIC-093 criterion 4, slice 5). Paths are repo-relative. Line numbers are as read in this worktree.

## Decision

| Item | Value | Kind |
|---|---|---|
| Decode size rule | Decode to fit inside 1600 x 1600 texels, keep the aspect ratio, never upscale. Decode at display size, not at file size. | Convention (see "Basis") |
| Refuse before decoding | Header pixel count above 24 Mpx (about 96 MiB of RGBA), or file above 20 MiB (existing cap). Read the header first. | Convention; the 20 MiB cap is existing code |
| Budget per picture (texture) | At most 9.8 MiB: 1600 x 1600 RGBA8 = 2 560 000 texels x 4 bytes. | Arithmetic from the rule above |
| Transient decode peak per picture | At most 96 MiB (24 Mpx x 4 bytes), freed after the resize. | Arithmetic; the peak is not measured today |
| Budget per card view | 32 MiB of picture texture, which is about three full-size pictures. | Convention |
| Cache | One LRU cache for all vault pictures, bounded at 64 MiB of texture bytes (about six full-size pictures). Evict the least recently used picture until under the bound. | Convention, modelled on the PDF cache |
| CPU copy | Drop the decoded RGBA after upload. Keep only the GPU texture in the cache. | Design rule, from the code analysis below |
| Figure the owner's machine must stay under | Pictures add at most 160 MiB above the rest of the app on the reference machine (64 MiB cache plus a 96 MiB decode peak), and the decode peak is taken once at a time. | Convention until measured |

The rule to remember: **no picture is decoded larger than 1600 px a side, no decode may start above 24 Mpx, and
the cache never holds more than 64 MiB of picture texture.** Every other figure follows from these three.

## What the code does today (measured by reading, not by running)

1. **Full-size decode.** `crates/studyfrog-ui/src/view/image.rs:35` and `:66` call `try_load_texture` with
   `SizeHint::default()`, which is `SizeHint::Scale(1.0)` (egui `src/load.rs:194-197`). The egui_extras image loader
   takes that hint as `_` and ignores it (`egui_extras-0.37.0/src/loaders/image_loader.rs:92`). It decodes the whole
   file with `image::load_image_bytes` (`src/image.rs:14-26`). So a picture is always decoded and uploaded at its
   full pixel size. SizeHint only affects SVG (`egui src/load/texture_loader.rs:52-58`), so it cannot cap a raster.

2. **Display does not change the texture.** `view/image.rs:37-39` sets `max_width(ui.available_width())`. That scales
   the drawn size only; the texture stays full size. There is no height cap, so a tall picture is unbounded in height.
   `view/occlusion_paint.rs:33` shows a 440 px height cap and a 1.5x scale cap, but only for the mask picture.

3. **CPU copy kept.** The decoded `Arc<ColorImage>` is stored in egui's `DecodeCache`
   (`egui_extras-0.37.0/src/loaders/background_decode.rs:15-18`, `image_loader.rs:13`). The cache is a `HashMap` with
   no eviction. It drops an entry only on `forget`, and the UI never calls `forget` or `forget_image` (grep of
   `crates/` finds no such call). So every distinct picture ever shown keeps its full RGBA in RAM.

4. **GPU copy kept.** `egui src/load/texture_loader.rs:119-131` (`end_pass`) removes only buckets that hold two or more
   entries and are unused this frame. A picture has one entry, so its texture is never removed. The option that
   would forget the CPU copy after upload, `reduce_texture_memory` (`texture_loader.rs`, the branch after
   `bucket.insert`), is not set anywhere in the repo (grep finds none), so it stays off. Net: both the RAM copy and the
   texture grow with every distinct picture, with no bound.

5. **Decode thread.** On native, egui_extras decodes on a spawned thread and returns `Pending` at once
   (`background_decode.rs`, the non-wasm branch of `decode`). The upload runs on the UI thread. This corrects the note
   in `docs/research/inline-images-markdown.md` and `docs/research/image-editor.md`, which say the decode runs on the
   UI thread. The first frame still pays the full-size upload on the UI thread.

6. **Size checks.** `crates/studyfrog-service/src/images.rs:15` sets `MAX_IMAGE_BYTES = 20 MiB`, checked at `:34-35`
   and `:53-54`. That limits the file, not the pixels. A 20 MiB PNG can decode to many times that size.

7. **No texture-size check.** `view/image.rs` never reads `max_texture_side`. egui asserts the side limit in debug
   builds (`egui src/context.rs:2824-2829`, `debug_assert!`), so an over-large picture panics in a debug build and
   fails the upload in a release build. The PDF path reads it (`view/pdf_page/draw.rs:26`, `view/pdf_page/scale.rs`
   `max_milli`), the picture path does not.

8. **Precedent to follow.** The PDF viewer has a pixel budget, `MAX_RENDER_PIXELS = 36_000_000`
   (`crates/studyfrog-pdf/src/limits.rs:15`), and a bounded LRU picture cache: `MAX_PAGE_PICTURES = 6` and
   `MAX_THUMB_PICTURES = 60` (`crates/studyfrog-ui/src/pdf_types/max_page_pictures.rs:4,7`), trimmed
   least-recently-used first (`crates/studyfrog-ui/src/pdf_cache.rs:18-40`). The picture cache should follow that shape.

## Estimates (arithmetic, not measured)

RGBA8 is 4 bytes per texel. Texture upload is assumed uncompressed, with no mipmaps (`TextureOptions::default()`).

| Source picture | Decoded today | Under the rule (1600 px side) |
|---|---|---|
| 4000 x 3000 JPEG (12 Mpx) | 48 MB RAM + 48 MB texture | about 1600 x 1200: 7.3 MB texture, no RAM kept |
| 8000 x 6000 (48 Mpx) | 192 MB RAM + 192 MB texture | refused by the 24 Mpx header check, or about 1600 x 1200 after decode |
| 20 MiB PNG at the file cap, about 24 Mpx | about 96 MB RAM + 96 MB texture | 24 Mpx is the refusal line; anything above is shown as a placeholder |
| 1600 x 1067 typical photo (1.7 Mpx) | 6.8 MB + 6.8 MB | unchanged, 6.8 MB texture |

With today's code, 20 pictures of 12 Mpx would hold about 1.9 GB (RAM plus GPU). Under the rule the same 20 pictures
hold at most 64 MiB of texture, because the cache evicts. This is why the cache bound matters more than the decode
rule: the rule caps one picture, the cache caps the sum.

The 1600 px side is chosen because a card column is about 800 logical px on a 2x display, so 1600 texels is what a
full-width picture draws at on the owner's screen. A larger side only spends memory the screen cannot show.

## Basis and reasons

- **Decode at display size.** Only the decoded texture size is under our control, and egui does not honour the hint
  for rasters (item 1 above). So decoding has to move into studyfrog. The `image` crate is already a dependency (`Cargo.toml:98`,
  png/jpeg/gif features), so no new crate is added. A small loader (header check, resize, upload, LRU) is roughly the
  size of `pdf_cache`. P10 keeps crates for hard problems, and resizing is not one of them here.
- **One bounded LRU, not egui's cache.** egui's caches cannot be bounded by bytes, and `forget` would only help after the
  full decode. Our cache owns the textures and never hands egui the full-size image, so it needs no `forget` calls.
- **Drop the CPU copy.** Once the texture exists, the RGBA is not needed for drawing. Keeping it doubles the memory.
- **Refuse before decode.** The header gives the pixel count without a decode (`ImageReader::into_dimensions`). A
  picture above 24 Mpx would need about 96 MiB transient just for the decode, so it is refused with the existing
  placeholder text instead of being decoded.
- **Why 24 Mpx.** A 4032 x 3024 phone photo is 12.2 Mpx and must be accepted. A 6000 x 4000 camera image is 24 Mpx and
  is accepted at the edge. The PDF limit of 36 Mpx would allow 144 MiB transient, which is too much for a study app.

## Alternatives considered

- Keep egui's loader and call `ctx.forget_image` on eviction. Rejected: the full-size decode still happens.
- Set `reduce_texture_memory`. Rejected: it is global, it does not cap the decode, and it forces re-decode of every
  picture on each use.
- Pre-scale files on import and store a thumbnail in `assets/`. Rejected for now: it changes the stored file and the
  backup, which EPIC-093 criteria 2 and 5 cover, and it does not help pictures already stored. Possible later for
  very large vaults.

## Measurement that confirms the budget (run later, on the owner's machine)

Per BENCHMARKING.md: idle machine, the owner's local machine (DEC-0096), `#[ignore]` test, release build, not run here.
The budget figures are not changed until this is recorded.

1. Record the machine's RAM (`free -h`) and GPU (`lspci`, `vulkaninfo --summary`). `machine.txt` does not record RAM today.
2. Decode and upload, one picture at a time, five runs each, for: a 4000 x 3000 JPEG, a 4000 x 3000 PNG, and a PNG
   near the 20 MiB cap. Record decode time, peak RSS (`VmHWM` in `/proc/self/status`), texture bytes
   (`byte_size` on the texture manager), and the first-frame time on the UI thread.
3. Cycle 20 distinct pictures through the cache and confirm steady texture bytes stay at or under 64 MiB, and that
   RSS stays under the 160 MiB figure above the idle baseline.
4. Card view: a card with three full-size pictures, frame time over 60 frames. Confirm it stays within the frame budget
   (16.6 ms, BENCHMARKING.md) on first draw and on re-draw.

Pass: peak decode at or under 96 MiB, cache at or under 64 MiB, first-frame upload within the frame budget.
Fail: lower the side cap to 1200 texels (the card column at 1x), record a DEC for the new figure, and repeat.

## Open points for the owner to confirm (do not block the slices)

- The 1600 px side and the 24 Mpx refusal line are conventions. Only step 2 above can confirm them.
- The 64 MiB cache and 32 MiB card budget are conventions. They are not in BENCHMARKING.md and should be added there
  only when measured.
- The reference machine's RAM is not recorded, so "stay under" is stated as an increment above the app's baseline,
  not as a share of total RAM.
