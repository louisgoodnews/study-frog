---
id: TASK-0284
type: task
title: "Scripted visit of the rehearsal card, reports and console on a 10k-note vault"
status: done
epic: EPIC-067
parents: ['STORY-0204']
estimate: 2
labels: [m14, perf, ui]
acceptance_criteria:
  - 'A script generates a 10k-note vault, opens the rehearsal card, the reports screen and the console, and records each screen''s frame summary'
  - 'The script states which of the three could not be measured in the environment it ran in'
---

## Context
Part of STORY-0204. The 10k-note vault matches the store benchmark.

## Description
Uses the opt-in capture of TASK-0283 and a fixed interaction script. Needs either a person at a window or a
screenshot harness that can drive a timed loop.

## Acceptance Criteria
- [x] The three screens are measured on a generated 10k-note vault
- [x] Unmeasured screens are named in the output

## Design Notes
- `scripts/bench-frame-time.sh` generates the 10k-note vault when missing/empty, visits `rehearse`, `reports` (all 9 tabs), and `console` (`logs --tail 50`), and writes `summary.csv` and `summary.txt` naming any unmeasured screens or refused steps.
- `app.toml` is pre-warmed in isolated `STUDYFROG_HOME` before Pass 1 so the first-run setup wizard does not overlay Pass 1 screens.

## Dependencies
TASK-0283; a machine with a display.

## Open Questions
- Whether the console screen can be opened by the control protocol in the same run.

## Verification (2026-11-29)
- Executed `scripts/bench-frame-time.sh` (`target/release/studyfrog`, `DISPLAY=:0`, `FRAME_TIME_MACHINE=homebox-ref`, 3 passes, clean exit via `ctl ui click "Exit StudyFrog"`):
  - **Run 1 (unmodified 10k-note vault, `docs/benchmarks/frame-time-1.4.0/`):** all 3 passes measured `rehearse` (med 1829–1921 us, p95 2646–3006 us), `reports` (med 848–879 us, p95 1761–1891 us), and `console` (med 939–993 us, p95 7544–11312 us). Contrary to the earlier comment in `bench-frame-time.sh:47-50` expecting `rehearse start/flip/rate/stop` to be refused on a notes-only vault, all `steps.csv` commands returned `ok=1` (notes were queued directly, 0 refused steps).
  - **Run 2 (10k-note vault + 5 seeded flashcards in `stack000`, `docs/benchmarks/frame-time-1.4.0/cards/`):** verifies active rehearsal-card rendering across all 3 passes (`rehearse` med 1860–2236 us, p95 2875–3637 us; `reports` med 863–880 us, p95 1800–1912 us; `console` med 862–1021 us, p95 5328–9684 us; all `steps.csv` `ok=1`).
