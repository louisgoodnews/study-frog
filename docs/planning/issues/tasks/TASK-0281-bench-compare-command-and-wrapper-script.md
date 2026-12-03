---
id: TASK-0281
type: task
title: "bench-compare command, wrapper script, and the repo-lint tests in the gate"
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
commits: []
pull_requests: []
labels: [m14, perf, tooling]
estimate: 1
created: 2026-11-22
updated: 2026-11-22
---

# TASK-0281: bench-compare command, wrapper script, and the repo-lint tests in the gate

## Description

Part of STORY-0202.

A subcommand of repo-lint, which already holds the repository's lints and their tests. The gate now runs its tests
(`cargo test` on tools/repo-lint), so the rule's tests cannot silently stop running.

## Definition of done

- [x] The subcommand prints one line and exits 1 only for a regression, 2 for bad input
- [x] The wrapper script exists, and check.sh runs the repo-lint tests (verified in the gate run)

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

- Checked here: two halves of one run gave no change (ratio 0.988); the same run 25% slower gave no change too,
  because its 9.8% spread sets the floor at 29%. That is the rule working, not a fault. Bad usage exited 2.

### Dependencies

STORY-0202, TASK-0280.
