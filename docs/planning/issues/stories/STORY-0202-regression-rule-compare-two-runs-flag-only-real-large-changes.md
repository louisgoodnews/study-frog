---
id: STORY-0202
type: story
title: "Regression rule: compare two runs and flag only real, large changes"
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
commits: [f2890f4e, 5624face, 8758a0dc]
pull_requests: []
labels: [m14, perf, tooling]
estimate: 5
created: 2026-11-22
updated: 2026-11-29
---

# STORY-0202: Regression rule: compare two runs and flag only real, large changes

## User story

- `repo-lint bench-compare` (`tools/repo-lint/src/bench_compare.rs`, std only, no new crate) implements the rule:
  a seeded bootstrap of 2000 resamples per side, the 2.5 and 97.5 percentiles of the ratio of medians, and the
  floor from the baseline's spread.
- `scripts/bench-compare.sh <baseline.ns> <new.ns>` is the command for the owner.
- The release check that uses the comparison is a separate task, because it needs the owner's runs.

## Acceptance criteria

- [x] The comparison implements the rule in EPIC-067 Decisions (TASK-0280)
- [x] Unit tests on synthetic runs with a known outcome pass (TASK-0280)
- [x] The verdict prints on one line; exit code 1 only for a regression (TASK-0281)
- [x] The release check compares the reference run with the saved baseline (TASK-0282; owner accepted the rule on 2026-11-29)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

EPIC-067 asks that a regression shows as a number and is caught before release. Without a rule, a noisy
run either hides a real slowdown or raises a false alarm on every run.

### Design Notes

- The floor uses the baseline's spread, so a noisy baseline needs a larger change to be flagged. A test
  shows that a 20% slowdown is not flagged against a baseline that spreads 48%.
- With 5 runs the interval is coarse. The line reports `more_runs_needed=yes` when a side should be repeated to 10.
- Improvements are reported, never failed.

### Dependencies

TASK-0280, TASK-0281, TASK-0282. TASK-0282 needs the owner's reference runs (STORY-0201).

### Open Questions

- The 5% floor is provisional (EPIC-067 Decisions). It is changed only with evidence from the owner's spread measurement.
