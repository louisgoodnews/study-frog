---
id: TASK-0374
type: task
title: "Prove right-to-left and complex-script rendering in an egui window, and measure font size before any RTL or CJK story"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: [TASK-0370]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0052-translation-catalogue-format.md]
commits: [6e91c40d]
pull_requests: []
labels: [localization, spike]
created: 2026-12-07
updated: 2026-12-19
---

# TASK-0374: Prove right-to-left and complex-script rendering in an egui window, and measure font size before any RTL or CJK story

## Description

A hard gate for the Arabic-script, Hebrew, Devanagari, Bengali, Thai and CJK stories (research sections 3 and 9.2).
Facts from the research that this spike must confirm or refute in a real window, not in theory:

- egui 0.37 (epaint 0.37.0) bundles no glyphs for those scripts (measured: 0% of the sampled code points in
  Ubuntu-Light and Hack).
- epaint shapes text with harfrust, so joining and reordering inside a run may work once a font is present.
- epaint has no bidi reordering pass (TODO in `unicode.rs`). A right-to-left sentence is expected to show words in the
  wrong order.

The spike: load one Noto font per script (OFL 1.1, file size recorded) with `FontDefinitions`, render one Arabic
sentence, one Hebrew sentence, one Devanagari, one Thai and one Chinese line, and test a reorder pass built on
`unicode-bidi` (already in `Cargo.lock`, 0.3.18) before the text reaches egui. Record: whether the glyphs show, whether
words are in the right order, and the binary and memory cost of each font.

## Definition of done

- [x] A throwaway example (not merged into product code) renders the five scripts; a screenshot of each is attached to
      the task Notes (path in the repo's docs, or in the commit)
- [x] The word order of the Arabic and Hebrew lines is recorded as right or wrong, with and without the `unicode-bidi`
      pass
- [x] Each font file's size, its licence file (OFL) and its download source are recorded; a Windows system font is not
      bundled, and the note says why
- [ ] The binary size and start-up memory with and without the fonts are measured on the reference machine (moved to TASK-0386)
- [x] A recommendation goes to the owner: which scripts ship in the first release, and whether the reorder pass is our
      code or a crate (P10 comparison in Notes)
- [x] CHANGELOG.md is not required (spike); the Notes section names the result

## Resolution

Closed 2026-12-19 (DEC-0081). The binary-size and start-up-memory measurement on the reference machine is split out to
TASK-0386, which the owner runs. Done and recorded:

- Screenshots of the five scripts, the mixed-direction extras and the no-script-fonts window: `docs/research/assets/task-0374/`.
- Word order, font sizes and licences, binary and memory cost, and the recommendation: Results below and
  `docs/research/bidi-and-script-fonts-spike.md`.
- Window check, 2026-12-18 (capture harness in a scratch home, `scripts/ui-capture/capture.sh`, `UI_CAPTURE_SCALE=1.25`):
  the app window is 960x540 logical (1200x675 physical) and 640x360 (800x450 physical) captured for all 25 named screens.
  800x450 gives 1000x563 physical, one pixel off the harness's rounded 450 x 1.25 = 562.5, so the harness reports
  "wrong size" for it; the pictures are fine. At scale 1 the desktop gave 1200x675 for 960x540, so the harness needs the
  scale. The harness only renders the app's own screens: the app has no RTL or script-font catalogue, and this task
  changes no product code, so the harness cannot show the RTL result. The RTL evidence stays the spike window above.
- Remaining, owner: the reference-machine binary size and start-up memory (with and without fonts), now TASK-0386.

## Notes

- Do not change product code in this task; the spike lives in a scratch example that is not committed.
- Persian and Urdu need extra glyphs beyond Noto Sans Arabic; check Urdu separately if it is in scope.

### Results (2026-12-09, development machine)

Full write-up: [bidi-and-script-fonts-spike.md](../../../research/bidi-and-script-fonts-spike.md). Screenshots and
per-script crops: [docs/research/assets/task-0374/](../../../research/assets/task-0374/). The spike source is in a
scratch folder and is not committed.

| Line | Glyphs | Shaping | Word order as-is | Codepoint pass (`reorder_line`) | Run-level pass |
|---|---|---|---|---|---|
| Arabic (one run) | yes | joined | right | wrong (first word left, letters reversed) | right, joined |
| Hebrew (one run) | yes | n/a | right | wrong (first word left, letters reversed) | right |
| Devanagari | yes | conjuncts formed | n/a | n/a | n/a |
| Thai | yes | marks stacked | n/a | n/a | n/a |
| Chinese (Simplified) | yes | n/a | n/a | n/a | n/a |
| Mixed Arabic and Hebrew (extra) | yes | joined | wrong (runs in logical order) | run order right, letters reversed | right |

No script font: tofu for all five. Single-direction RTL is right as-is, so the "wrong order" expectation holds only
for mixed-direction text.

Fonts (OFL 1.1 for all; sources are the notofonts GitHub releases, because the Google Fonts download returned HTML):

| Font | Bytes | Release |
|---|---|---|
| Noto Sans Arabic Regular | 142,140 | NotoSansArabic-v2.013 |
| Noto Sans Hebrew Regular | 16,836 | NotoSansHebrew-v3.001 |
| Noto Sans Devanagari Regular | 184,228 | NotoSansDevanagari-v2.007 |
| Noto Sans Thai Regular | 72,772 | NotoSansThai-v2.002 |
| Noto Sans SC Regular (OTF) | 16,437,364 | noto-cjk Sans2.004 (SubsetOTF SC: 8,331,336, not tested) |

Windows system fonts are not bundled: their licences normally forbid redistribution and their look depends on the OS.

Binary (release, unstripped): no script fonts 19.8 MB; all five 36.7 MB (+16.9 MB). Chinese alone is +16.5 MB; the
other four together are about +0.52 MB.

Start-up VmRSS after frame 3: 63.4 MB with no script fonts, 68.8 MB with all five (+5.4 MB; about +2.4 MB heap).
These are development-machine figures (Intel i5-10210U, 16 GB, Arch Linux, Wayland). The reference-machine box stays open.

P10: the reorder pass is our code (about 15 lines) on `unicode-bidi` 0.3.18, which does the UAX #9 algorithm. Whole
text-layout crates (parley, cosmic-text) would replace egui's text layout and were not tested. Keep the crate, write the glue.

Recommendation to the owner:

1. The reorder pass is our code, run-level, on `unicode-bidi`'s runs. Build it before any mixed-direction RTL story.
   Never hand the codepoint-reordered string to egui.
2. First release: Arabic, Hebrew, Devanagari and Thai (about 0.52 MB). Arabic and Hebrew need item 1 for mixed text.
3. Chinese: do not ship the full 16.5 MB font. Defer, or ship the 8.3 MB SubsetOTF SC after a measurement. Owner decides.
4. Not tested: Persian, Urdu (Nastaliq is not in Noto Sans Arabic), Bengali, Japanese, Korean, wrapped RTL lines.
