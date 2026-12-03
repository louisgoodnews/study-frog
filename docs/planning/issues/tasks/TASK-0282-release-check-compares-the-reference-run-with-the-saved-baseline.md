---
id: TASK-0282
type: task
title: "Release check: compare the reference run with the saved baseline before tagging"
status: done
resolution: completed
priority: medium
story: STORY-0202
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [ec88f3ed, 5b8d8d8e, c9af8a70, c0d6a436, 13304582, 5624face, 8758a0dc]
pull_requests: []
labels: [m14, perf, docs]
estimate: 1
created: 2026-11-22
updated: 2026-11-29
---

# TASK-0282: Release check: compare the reference run with the saved baseline before tagging

## Description

Part of STORY-0202: "a change that slows a hot path past its budget or its baseline is caught before release."

Document the step and where its output goes. The step is run by the owner, on the owner's machine, before tagging.

## Definition of done

- [x] The release steps are in BENCHMARKING.md (section "Release 1.0.0 check")
- [x] A regression verdict blocks the release unless the owner accepts it in writing (owner sign-off recorded 2026-11-29)

## Resolution

### Run (2026-11-24, reference machine)

- `cargo bench --workspace` and a second reference run of the same code (commit 76461b6) were compared per case with
  `scripts/bench-compare.sh` against `docs/benchmarks/reference-1.0.0/`. Verdict: 16 of 28 cases `regression`, 12 `no-change`.
  The code did not change between runs, and the machine state did (one busy process against fourteen). The criterion
  run of `cargo bench --workspace` agrees with the first run, so the second script run is the outlier.
- Per the criterion above the regression verdict blocks the tag until the owner accepts it in writing or a repeat run
  clears it. The task stays in `review`; the owner's decision is pending.

### Repeat runs (2026-11-24, owner decision)

- Runs 3 and 4 (`docs/benchmarks/repeat-1.0.0/`) agree with run 2 (no-change on all 28 cases) and with each other. Against
  run 1 they give regression for 16 to 17 cases. The regression persists after repeated runs, so the tag is not made.

## Notes

### Design Notes

- BENCHMARKING.md's budget numbers are not changed here (STORY-0203).

### Dependencies

TASK-0278 and TASK-0279 (runs on the owner's machine), STORY-0203 (baselines).

### Open Questions

- Whether the release checklist lives in BENCHMARKING.md or in the release process document.
