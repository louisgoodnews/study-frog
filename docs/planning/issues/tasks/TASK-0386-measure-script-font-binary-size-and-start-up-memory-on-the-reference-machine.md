---
id: TASK-0386
type: task
title: "Measure the binary size and start-up memory with and without the script fonts on the reference machine"
status: backlog
resolution: null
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
updated: 2026-12-19
---

# TASK-0386: Measure the binary size and start-up memory with and without the script fonts on the reference machine

## Description

Split out of TASK-0374 when that spike was closed. The spike measured the binary size and start-up memory on the
development machine (19.8 MB without script fonts, 36.7 MB with all five; start-up VmRSS 63.4 MB and 68.8 MB). The
reference machine has not been measured, so those figures are not yet a budget. The owner runs this on `homebox-ref`.

## Definition of done

- [ ] Release binary size measured on the reference machine, with and without the Noto script fonts (Arabic, Hebrew,
      Devanagari, Thai; Chinese recorded separately)
- [ ] Start-up VmRSS after frame 3 measured on the reference machine, with and without the fonts, using the same
      procedure as the development-machine figures in `docs/research/bidi-and-script-fonts-spike.md`
- [ ] Figures and the machine's details (CPU, kernel, governor) recorded in this task's Resolution

## Resolution

When closed: the reference-machine figures beside the development-machine ones. When dropped: why.

## Notes

- No code change is needed for the measurement. It is a run on the reference machine, as in `docs/guides/BENCHMARKING.md`.
