# Bidi and script fonts in an egui window (TASK-0374 spike)

Date: 2026-12-09. Task: `docs/planning/issues/tasks/TASK-0374-prove-bidi-and-script-fonts-in-an-egui-window.md`.
Research basis: [fluent-catalogue-strategy.md](fluent-catalogue-strategy.md) sections 3 and 9.2.
Screenshots: [assets/task-0374/](assets/task-0374/).

The spike is a throwaway cargo project. It is not committed and not part of product code. It lives in the
session scratch folder (`bidi-spike/`), and only this write-up and the PNGs are kept in the repo.

## Setup

- egui and eframe 0.37.0 (epaint 0.37.0, egui-winit 0.37.0), copied `Cargo.lock` from the workspace so the versions
  match. `unicode-bidi` 0.3.18. `png` 0.18.1 (the version already in the lock file) for writing screenshots.
- Fonts loaded with `FontDefinitions`: egui's default fonts stay first, the script font is appended as a fallback to
  `Proportional` and `Monospace`. Fonts are embedded with `include_bytes!`, one Cargo feature per script.
- Screenshots: `ViewportCommand::Screenshot(ScreenshotCallback)`, which is what `Context::request_screenshot` sends.
  In egui 0.37 the reply is a callback that gets an `Arc<ColorImage>`, not an `Event::Screenshot`. The window closes
  itself after the second shot. Each run was a few seconds.
- Reorder pass, two variants:
  - **Codepoint pass** (`reorder::visual_line`): `BidiInfo::reorder_line` returns the whole line in visual order.
  - **Run-level pass** (`reorder::visual_runs`): `BidiInfo::visual_runs` gives the directional runs in visual order.
    Each run keeps its logical characters. egui draws the runs left to right in that order.

## Fonts

| Script | File used | Source (official) | Size (bytes) | Licence |
|---|---|---|---|---|
| Arabic | NotoSansArabic-Regular.ttf (unhinted) | github.com/notofonts/arabic, release NotoSansArabic-v2.013, zip | 142,140 | SIL OFL 1.1, "Copyright 2022 The Noto Project Authors" (OFL.txt in zip) |
| Hebrew | NotoSansHebrew-Regular.ttf (unhinted) | github.com/notofonts/hebrew, release NotoSansHebrew-v3.001, zip | 16,836 | OFL 1.1 (OFL.txt in zip) |
| Devanagari | NotoSansDevanagari-Regular.ttf (unhinted) | github.com/notofonts/devanagari, release NotoSansDevanagari-v2.007, zip | 184,228 | OFL 1.1 (OFL.txt in zip) |
| Thai | NotoSansThai-Regular.ttf (googlefonts/ttf) | github.com/notofonts/thai, release NotoSansThai-v2.002, zip | 72,772 | OFL 1.1 (OFL.txt in zip) |
| Chinese (Simplified) | NotoSansCJKsc-Regular.otf | github.com/notofonts/noto-cjk, release Sans2.004, `08_NotoSansCJKsc.zip` | 16,437,364 | OFL 1.1 (LICENSE in zip) |

Notes on the sources:

- The Google Fonts download link (`fonts.google.com/download`) returned an HTML page, not a zip, so the GitHub release
  zips were used. These are the same Noto families under OFL.
- Hebrew is small (about 17 KB) because the Hebrew block has few glyphs. It is not a truncated file.
- Subset: the same Sans2.004 release has `05_NotoSansCJK-SubsetOTF.zip`, which holds per-region subset OTFs.
  `SubsetOTF/SC/NotoSansSC-Regular.otf` is 8,331,336 bytes. It was not tested in this spike.
- A Windows system font (Microsoft YaHei, Nirmala UI, Leelawadee UI) is not bundled. Their licences normally do not
  allow redistribution, and their look would depend on the OS. See fluent-catalogue-strategy.md section 3.3.
- Licence texts: each zip's OFL.txt or LICENSE was kept next to the font in the scratch folder. All five are OFL 1.1.

## Results

Judged on the screenshots at 1.25 scale, with zooms. Egui 0.37 default fonts (Ubuntu-Light, Hack) were present in
every run.

| Line | Glyphs show | Shaping | Word order, as-is | Word order, codepoint pass | Word order, run-level pass |
|---|---|---|---|---|---|
| Arabic, one run | yes | letters joined | **right** | **wrong**: first word on the left, letters of each word reversed, joins broken | **right**, joined |
| Hebrew, one run | yes | n/a (no joining) | **right** | **wrong**: first word on the left, letters reversed inside each word | **right** |
| Devanagari | yes | conjunct forms (for example in "प्रश्न") appear | n/a (LTR) | n/a | n/a |
| Thai | yes | vowel and tone marks stack above the consonant ("นี้") | n/a (LTR) | n/a | n/a |
| Chinese | yes | n/a | n/a | n/a | n/a |
| Extra: Arabic with a Latin word and digits | yes | joined | **wrong**: runs in logical order (اضغط, Enter, chunk, 2026) | run order right, but letters reversed in the Arabic words | **right**: 2026, then the Arabic, Enter, then اضغط on the right |
| Extra: Hebrew with a Latin word and digits | yes | n/a | **wrong**, same as above | run order right, letters reversed | **right** |
| Control: no script font | tofu (box) for all five scripts | n/a | n/a | n/a | n/a |

What this says:

1. Glyphs show, once a script font is added. Without it, all five scripts show tofu.
2. Shaping works in a real window. Arabic letters join, and Devanagari and Thai marks are placed.
3. **The expectation that a single RTL line is in the wrong order is refuted.** A right-to-left line with one direction
   is already in the correct order as-is, because epaint shapes an RTL run as RTL.
4. **The expectation that the line is wrong is confirmed for mixed-direction text.** A Latin word or a number inside an
   Arabic or Hebrew sentence comes out with the runs in logical order.
5. The codepoint pass (`visual_line`) is wrong for every RTL line. It reverses codepoints, so letters inside words are
   reversed, joins break, and egui reorders again on top. Do not use it.
6. The run-level pass (`visual_runs`) is right for both single-direction and mixed-direction lines in this test.
   Multi-line wrapping of RTL text was not tested.

Screenshots (repo, `docs/research/assets/task-0374/`):

- `all-fonts-window-top.png`, `all-fonts-window-bottom.png`: all five scripts, the extra mixed lines, with and without passes.
- `no-script-fonts-window-top.png`: the control run, tofu for every script.
- Crops per script: `arabic.png`, `hebrew.png`, `devanagari.png`, `thai.png`, `chinese.png`, and
  `mixed-direction-extras.png`.

## Binary size

Release build (default profile, no LTO, not stripped), `cargo build --release` with the feature set shown. Deltas
are against the build with no script font.

| Build | Size, bytes (unstripped) | Delta, bytes | Stripped size, bytes |
|---|---|---|---|
| no script fonts | 19,815,592 | 0 | 14,230,720 |
| + Arabic only | 19,982,896 | +167,304 | |
| + Hebrew only | 19,857,824 | +42,232 | |
| + Devanagari only | 20,024,984 | +209,392 | |
| + Thai only | 19,913,784 | +98,192 | |
| + Chinese only | 36,278,200 | +16,462,608 | |
| all five | 36,696,448 | +16,880,856 | 31,104,576 (+16,873,856) |

The four smaller fonts together add about 0.52 MB. Chinese adds 16.5 MB.

## Start-up memory

Measured from `/proc/self/status` after the third frame, with one window open. The figures are from the final runs
of each build. Earlier runs of the same builds were within 0.3 MB.

| Build | VmRSS (kB) | RssAnon (kB) | RssFile (kB) |
|---|---|---|---|
| no script fonts | 63,380 | 18,472 | 34,332 |
| all five fonts | 68,752 | 20,868 | 34,204 |

The difference is +5,372 kB in total, of which +2,396 kB is anonymous (heap). The file-backed part does not grow:
the embedded font bytes are mapped pages that are read only when a glyph is needed. This is a start-up figure, not a
steady-state figure after scrolling.

**Machine: development laptop, not the reference machine.** Intel Core i5-10210U (1.6 GHz base), 16 GB RAM,
Arch Linux with kernel 7.3.7, Wayland session (`WAYLAND_DISPLAY=wayland-0`), eframe 0.37.0 with the glow backend,
rustc 1.99.1. The reference-machine figures are still open in TASK-0374.

## P10: build or buy the reorder pass

Principle P10 (`docs/rules/principles.md`): build our own when we can do better than a crate, but keep crates for hard
general problems.

- **Ours on `unicode-bidi`** (`src/reorder.rs` in the spike, about 15 lines): the crate computes the UAX #9 levels and
  runs; our code only turns the runs into text pieces for egui. This is the one that works.
- **Codepoint reorder with `reorder_line`**: measured wrong. The crate returns visual codepoint order, which is the wrong
  thing to hand to egui, because egui then lays the text out a second time. This is a choice of output, not a crate bug.
- **Whole text-layout crates** (for example parley, or cosmic-text): they do bidi, shaping and line breaking, but they
  replace egui's text layout, not a single function. That is a rebuild of the text stack, far bigger than the RTL gap.
  Not tested here. Not surveyed beyond these two.
- **No crate was found that does the whole job for egui 0.37** inside the workspace. A wider crates.io survey was not done.

Recommendation: keep `unicode-bidi` for the algorithm (hard general problem, P10), and write the run-level glue as our
code. Do not adopt a whole text-layout crate for this gate. Revisit only if the run-level pass fails on wrapped lines.

## Recommendation for the owner

1. **Reorder pass:** our code, on `unicode-bidi`'s runs. Build it before any mixed-direction RTL story. It is not needed
   for single-direction Arabic or Hebrew lines, but Arabic and Hebrew UI text with Latin words or numbers is wrong
   without it. Wrapped-line behaviour still needs a test.
2. **First release:** Arabic, Hebrew, Devanagari and Thai can ship. Together they add about 0.52 MB to the binary.
   The Arabic and Hebrew stories depend on item 1. Devanagari and Thai do not need the pass.
3. **Chinese:** do not ship the full Noto Sans SC (16.5 MB). Either defer Chinese to a later release, or ship the
   SubsetOTF SC (8.3 MB, unmeasured). This is the owner's call on binary size.
4. **Not tested in this spike:** Persian and Urdu (Urdu Nastaliq is not in Noto Sans Arabic), Bengali, Japanese, Korean,
   and text wrapping of RTL lines. Each needs its own check before its story.
5. **Reference-machine figures:** the binary and memory numbers above are from the development machine. TASK-0374
   keeps that Definition-of-done box open.

## Problems found while doing this

- Egui 0.37 has no `Event::Screenshot`. The reply is a callback on `ViewportCommand::Screenshot`.
- The eframe 0.37 `App` trait takes `ui(&mut self, &mut Ui, &mut Frame)`, not `update(ctx, ...)`.
- The window was clamped to about 540 points tall, so the rows were captured in two shots, with a scroll offset for the
  second. An offset of 10000 left the second shot blank. The final offset is 460 points.
- The first runs did not show the last rows. Fixed by the scroll offset above.
