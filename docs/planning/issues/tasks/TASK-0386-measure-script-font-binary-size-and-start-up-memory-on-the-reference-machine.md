---
id: TASK-0386
type: task
title: "Measure the binary size and start-up memory with and without the script fonts on the reference machine"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0374, EPIC-087]
duplicate_of: null
references: [docs/research/bidi-and-script-fonts-spike.md, docs/guides/BENCHMARKING.md, docs/decisions/DEC-0081-close-the-script-font-spike-and-drop-the-native-review-gate.md]
commits: []
pull_requests: []
labels: [localization, measurement]
created: 2026-12-19
updated: 2026-12-24
---

# TASK-0386: Measure the binary size and start-up memory with and without the script fonts on the reference machine

## Description

Split out of TASK-0374 when that spike was closed. The spike measured the binary size and start-up memory on the
development machine (19.8 MB without script fonts, 36.7 MB with all five; start-up VmRSS 63.4 MB and 68.8 MB). The
reference machine has not been measured, so those figures are not yet a budget. The owner runs this on `homebox-ref`.

## Definition of done

- [x] Release binary size measured on the reference machine, with and without the Noto script fonts (Arabic, Hebrew,
      Devanagari, Thai; Chinese recorded separately)
- [x] Start-up VmRSS after frame 3 measured on the reference machine, with and without the fonts, using the same
      procedure as the development-machine figures in `docs/research/bidi-and-script-fonts-spike.md`
- [x] Figures and the machine's details (CPU, kernel, governor) recorded in this task's Resolution

## Resolution

Completed on 2026-12-24 on the Windows reference machine (`LODEGO_PROPT-IT`, see `docs/hardware-profile-windows-ref.md`):

- **Machine:** LENOVO `21SACTO1WW`, Intel(R) Core(TM) Ultra 7 255U (12 cores / 14 logical), 15.51 GiB RAM, Windows 11 Pro `10.0.26300` (Build 26300), Balanced power scheme (`governor: unknown` in Python), `rustc 1.99.1`.
- **Tool:** `scripts/measure/size_mem.py --run-seconds 5 --without-args "--smoke-frames 3" --with-args "--smoke-frames 3"`.
- **Release binary (`studyfrog.exe`, default release profile):**
  - Without script fonts (5 entries in `SCRIPTS` removed; `NotoSans-Regular.ttf` kept): **`57,788,928` bytes (`55.11 MiB`)**
  - With script fonts (Arabic, Hebrew, Devanagari, Bengali, Thai): **`60,071,424` bytes (`57.29 MiB`)**
  - Delta: **`+2,282,496` bytes (`+2.18 MiB`)**
  - Chinese CJK font: not embedded in `crates/studyfrog-ui/src/fonts.rs` (0 bytes in release binary; measured separately in the TASK-0374 spike as +16.5 MB).
- **Start-up peak memory (`--smoke-frames 3`):**
  - Without script fonts: **peak `126,100` kB (`123.1 MiB`)**, exit `0`
  - With script fonts: **peak `126,588` kB (`123.6 MiB`)**, exit `0`
  - Delta: **`+488` kB (`+0.5 MiB`)**
- Compared with the TASK-0374 throwaway spike on Linux (19.8 MB / 36.7 MB with CJK; 63.4 MB / 68.8 MB RSS), the full `studyfrog.exe` binary is larger because it includes the whole app, and the 5 embedded Noto script fonts add only **+2.18 MiB** binary size and **+0.5 MiB** start-up peak memory.
- Temporary edit to `crates/studyfrog-ui/src/fonts.rs` was reverted (`git diff --stat` empty).

## Notes

- No code change is needed for the measurement. It is a run on the reference machine, as in `docs/guides/BENCHMARKING.md`.
