---
id: TASK-0283
type: task
title: "Opt-in frame-time capture in the app window"
status: done
resolution: completed
priority: medium
story: STORY-0204
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a8b26e12, 01b9a1a3, f2cdfe1b]
pull_requests: []
labels: [m14, perf, ui]
estimate: 3
created: 2026-11-22
updated: 2026-11-29
---

# TASK-0283: Opt-in frame-time capture in the app window

## Description

Part of STORY-0204. The egui test harness does not show what a window shows.

An opt-in recorder in the app shell, off by default, so normal runs are unaffected. The summary function is
tested on synthetic durations.

## Definition of done

- [x] Opt-in capture writes the summary on exit
- [x] The summary is pure and tested

## Resolution

### Verification (2026-11-29)

- Live release window runs (`target/release/studyfrog --frame-times <FILE>`) on `DISPLAY=:0` (`homebox-ref`, 6 passes across 10k-note and 10k+cards vaults, cleanly closed via `ctl ui click "Exit StudyFrog"`):
  - Every `frames-{1,2,3}.csv` wrote `frame,screen,frame_us` rows (`2879`–`2959` rows per pass).
  - Every `app-{1,2,3}.log` recorded exit summary, e.g. `INFO frame_times wrote 2958 frames to ... median_us=884 p95_us=2135 worst_us=8994 dropped=0` (notes-only pass 1) and `median_us=884 p95_us=2243 worst_us=5328 dropped=0` (cards pass 1).
- Pure unit tests: `RUST_MIN_STACK=16777216 cargo test -p studyfrog-ui --test frame_times` (`12 passed; 0 failed`).

## Notes

### Design Notes

- Covers the UI-thread frame time as the app sees it. Does not cover GPU, compositor, or input latency.
- Verified live on `DISPLAY=:0` (`homebox-ref`): `FILE` keeps strict 3-column CSV (`frame,screen,frame_us`) required by `scripts/bench-frame-time.sh`, while `frame_times::finish` logs the exit summary (`frames`, `median_us`, `p95_us`, `worst_us`, `dropped`) via `studyfrog_log::log_info!` to stderr.

### Dependencies

STORY-0204. A display (the owner's machine).

### Open Questions

- Where in the app shell the timer starts.
