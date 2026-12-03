---
id: STORY-0204
type: story
title: "Frame time of the rehearsal card, reports and console measured in the running window"
status: done
resolution: completed
priority: medium
epic: EPIC-067
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [21804391, 01b9a1a3]
pull_requests: []
labels: [m14, perf, ui]
estimate: 5
created: 2026-11-22
updated: 2026-11-29
---

# STORY-0204: Frame time of the rehearsal card, reports and console measured in the running window

## User story

- An opt-in capture in the app records the time of each frame of the open screen and writes a summary on exit.
- A scripted visit opens the three screens on a generated 10k-note vault and records each summary.

## Acceptance criteria

- [x] Frame time of the rehearsal card, the reports screen and the console on a large vault is recorded from the running window
- [x] Each screen reports median, p95 and worst frame over a fixed script of interactions, with the machine identity
- [x] The frame budget is set from the owner's baseline, not here

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The benchmarks cover the maths and the data paths, not what the user sees. EPIC-067 asks for frame time of the
interactive screens, measured in the window (EPIC-067 Decisions).

### Design Notes

- What this covers: CPU time of the frame on the UI thread, as seen by the app.
- What this does not cover: GPU time, compositor and display latency, and input latency. Say so in the report.
- Verified in `docs/contributing/BENCHMARKING.md` (`## Frame-time baseline (1.4.0, STORY-0204, TASK-0284)`) and `docs/benchmarks/frame-time-1.4.0/` (`summary.csv`, `summary.txt`, `machine.txt`, `steps.csv`, plus `cards/` run with 5 flashcards): `rehearse` is the slowest measured screen by median (1.83–2.24 ms median, 2.65–3.64 ms p95; `console` spikes to 5.33–11.31 ms on 12–15 frame samples; `reports` 0.85–0.88 ms median, 1.76–1.91 ms p95). AC #3 explicitly defers setting the frame budget to the owner.
- The measurement needs a person at a window, or a screenshot harness that drives a timed frame loop. The app
  already has `--screenshot` demos; whether one can drive a timed loop is an open question.
- The clock is passed into the summary function, not read inside it (P2).

### Dependencies

TASK-0283, TASK-0284. A machine with a display (the owner's machine, or a container with a virtual display).

### Open Questions

- Whether the `--screenshot` harness can drive a fixed interaction script with timing.
