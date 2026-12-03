---
id: STORY-0201
type: story
title: "Reference runs on the owner's machine, with the machine's identity recorded"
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
commits: [f2890f4e, e866dbec]
pull_requests: []
labels: [m14, perf, tooling]
estimate: 5
created: 2026-11-22
updated: 2026-11-29
---

# STORY-0201: Reference runs on the owner's machine, with the machine's identity recorded

## User story

- `scripts/bench-machine.sh` writes the machine identity (CPU model, logical CPUs, kernel, rustc, commit, dirty
  files) and the hygiene state (governor, boost, SMT, load, busy processes), and warns for each item not met.
- `scripts/bench-reference.sh` runs every budgeted case of BENCHMARKING.md, N times, each invocation a separate
  process, and writes one median per invocation (ns) to `<out>/<case>.ns`. It extends a noisy case to 10 runs.
- Interleaving two builds is a separate task, because it needs two built binaries.

## Acceptance criteria

- [x] Each budgeted benchmark runs at least 5 times on the reference machine (ADR 0014), and every median is saved (28 of 28, `docs/benchmarks/reference-1.0.0/`)
- [x] Every saved result carries the machine identity, the commit and the hygiene state of its run (TASK-0277)
- [x] A case whose 5 medians spread more than 5% is repeated to 10 runs (TASK-0278)
- [x] Two builds run interleaved, so the comparison is paired (TASK-0279)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

EPIC-067 Decisions: benchmarks run on the owner's local machine on a schedule, baselines are per machine,
and each side gets 5 interleaved invocations (10 when the spread is above 5%). The 0.3.0 run showed a 2x gap
between machines with no code change, so a result without its machine is not comparable.

### Design Notes

- The script runs on the same machine as the baseline only. It never compares across machines.
- Criterion baselines are saved as `<label>-run<i>`, so criterion's own reports can read any run later.
- Hostname and user name are not recorded; the owner gives the machine a label.
- The container used to build this has no cpufreq or boost controls, so it is not a reference machine.
  A test run there spread 9.8% over 5 runs and was extended to 10 (see TASK-0278).

### Dependencies

- Verified 2026-11-29: `TASK-0279` (`scripts/bench-paired.sh` + `scripts/bench-compare.sh`) executed cleanly on the `ADR 0014` reference machine `homebox-ref`, unblocking and completing `STORY-0201`. (Supersedes the 2026-11-25 parking note.)
- Unblocked by ADR 0014 (2026-11-24): this machine is the reference.

TASK-0277, TASK-0278, TASK-0279. STORY-0202 uses the output.

### Open Questions

- The idle run-to-run spread under controlled root hygiene (`EPIC-067` Open Questions) is not measured yet and transfers to `STORY-0203`.
